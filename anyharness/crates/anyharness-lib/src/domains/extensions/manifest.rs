use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionPackageIdentity {
    pub namespace: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("extension identity is invalid")]
    InvalidIdentity,
    #[error("manifest publisher, name, or version does not match the requested package")]
    IdentityMismatch,
    #[error(
        "this extension declares no supported contribution; themes, icon themes, grammars, snippets, and language declarations can be installed, and extension code is never executed"
    )]
    NoSupportedContributions,
    #[error("manifest contributions are missing or malformed")]
    InvalidContributions,
    #[error("contribution resource paths must stay inside the extension directory")]
    InvalidResourcePath,
}

impl ExtensionPackageIdentity {
    pub fn directory_name(&self) -> Result<String, ManifestError> {
        for value in [&self.namespace, &self.name] {
            if value.is_empty()
                || value.len() > 128
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                || !value.as_bytes()[0].is_ascii_alphanumeric()
            {
                return Err(ManifestError::InvalidIdentity);
            }
        }
        if !valid_version(&self.version) {
            return Err(ManifestError::InvalidIdentity);
        }
        Ok(format!("{}.{}-{}", self.namespace, self.name, self.version))
    }
}

fn valid_version(version: &str) -> bool {
    if version.len() > 128 {
        return false;
    }
    let (base, build) = version
        .split_once('+')
        .map_or((version, None), |(base, build)| (base, Some(build)));
    let (core, pre) = base
        .split_once('-')
        .map_or((base, None), |(core, pre)| (core, Some(pre)));
    let numbers: Vec<_> = core.split('.').collect();
    if numbers.len() != 3
        || numbers.iter().any(|n| {
            n.is_empty()
                || !n.bytes().all(|b| b.is_ascii_digit())
                || (n.len() > 1 && n.starts_with('0'))
        })
    {
        return false;
    }
    for (value, is_pre) in [(build, false), (pre, true)] {
        if let Some(value) = value {
            for part in value.split('.') {
                if part.is_empty()
                    || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    || (is_pre
                        && part.len() > 1
                        && part.starts_with('0')
                        && part.bytes().all(|b| b.is_ascii_digit()))
                {
                    return false;
                }
            }
        }
    }
    true
}

pub fn inspect_install_manifest(
    raw: &Value,
    expected: &ExtensionPackageIdentity,
) -> Result<Vec<PathBuf>, ManifestError> {
    expected.directory_name()?;
    // Registry identifiers are case-insensitive and the registry's own casing
    // need not match the manifest's: Open VSX lists `golang.Go` for a package
    // whose manifest says `golang`/`go`, and `devsense` for a manifest that
    // says `DEVSENSE`. Compare publisher and name without regard to ASCII case,
    // and keep the version exact because versions are not case-insensitive.
    let matches = |key: &str, expected: &str| {
        raw.get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case(expected))
    };
    if !matches("publisher", &expected.namespace)
        || !matches("name", &expected.name)
        || raw.get("version").and_then(Value::as_str) != Some(expected.version.as_str())
    {
        return Err(ManifestError::IdentityMismatch);
    }
    // `extensionDependencies` and `extensionPack` name other packages an
    // extension host would load first. This runtime has no extension host, so
    // the installer treats both as metadata: a package installs the declarative
    // contributions it carries itself, and a pack that carries none is refused
    // below for that reason alone.
    let contributions = match raw.get("contributes") {
        Some(Value::Object(contributions)) => contributions,
        Some(_) => return Err(ManifestError::InvalidContributions),
        None => return Err(ManifestError::NoSupportedContributions),
    };
    let mut resources = Vec::new();
    let mut supported = 0usize;
    for (key, value) in contributions {
        // `main`, `browser`, and code-backed contributions (commands, menus,
        // configuration, ...) describe an extension host this runtime does not
        // have. They are inert package metadata: the installer admits the
        // declarative contributions beside them and never loads or runs code.
        if !matches!(
            key.as_str(),
            "themes" | "iconThemes" | "productIconThemes" | "grammars" | "snippets" | "languages"
        ) {
            continue;
        }
        let optional_path = key == "languages";
        supported += 1;
        let entries = value
            .as_array()
            .filter(|a| !a.is_empty())
            .ok_or(ManifestError::InvalidContributions)?;
        for entry in entries {
            if !entry.is_object() {
                return Err(ManifestError::InvalidContributions);
            }
            if optional_path
                && !entry
                    .get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| !id.is_empty())
            {
                return Err(ManifestError::InvalidContributions);
            }
            let path_key = if optional_path {
                "configuration"
            } else {
                "path"
            };
            match entry.get(path_key) {
                None if optional_path => {}
                Some(Value::String(path)) => resources.push(resource_path(path)?),
                _ => return Err(ManifestError::InvalidResourcePath),
            }
        }
    }
    if supported == 0 {
        return Err(ManifestError::NoSupportedContributions);
    }
    Ok(resources)
}

fn resource_path(raw: &str) -> Result<PathBuf, ManifestError> {
    if raw.is_empty() || raw.contains(['\\', ':']) || raw.chars().any(char::is_control) {
        return Err(ManifestError::InvalidResourcePath);
    }
    let mut path = PathBuf::new();
    for part in Path::new(raw).components() {
        match part {
            Component::CurDir => {}
            Component::Normal(value) if !value.to_string_lossy().ends_with(['.', ' ']) => {
                path.push(value)
            }
            _ => return Err(ManifestError::InvalidResourcePath),
        }
    }
    if path.as_os_str().is_empty() {
        return Err(ManifestError::InvalidResourcePath);
    }
    Ok(path)
}
