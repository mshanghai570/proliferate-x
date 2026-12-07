//! A runtime-local, encrypted vault for OpenCode's built-in provider keys.
//!
//! The hosted credential vault is a managed capability: it needs a product
//! account and a reachable control plane. The standalone desktop has neither,
//! so OpenCode's built-in provider keys live here instead. Managed state always
//! wins — a harness present in an applied `agent-auth/state.json` is never
//! overridden by this vault — and these choices never travel through the
//! courier or appear in a managed state document.

mod store;
#[cfg(test)]
mod tests;
mod validation;

use super::route_auth::profile::{ApiKeyProfile, HarnessSources, ResolvedSource};
use super::route_auth::{self, AgentRuntimeAuthProfile, RouteAuthError};
use crate::domains::sessions::mcp_bindings::crypto::{
    decrypt_bytes, encrypt_bytes, load_data_cipher_from_env, SessionDataCipher,
};
use model::{LocalApiKeyInput, LocalApiKeyInventory, LocalApiKeySummary, SealedKey};

pub mod model;

#[derive(Debug, thiserror::Error)]
pub enum LocalApiKeyError {
    #[error("Invalid local API key. {0}")]
    Invalid(&'static str),
    #[error("Local API key was not found.")]
    NotFound,
    #[error("Restart the desktop app to restore its encryption key.")]
    MissingKey,
    #[error(
        "Managed authentication is active. Local keys are paused while that profile is applied."
    )]
    ManagedAuth,
    #[error("Local API key settings could not be accessed.")]
    Unavailable,
}

pub struct LocalApiKeyManager {
    home: std::path::PathBuf,
    cipher: Option<SessionDataCipher>,
}

impl LocalApiKeyManager {
    pub fn from_home(home: &std::path::Path) -> Result<Self, LocalApiKeyError> {
        Ok(Self {
            home: home.to_owned(),
            cipher: load_data_cipher_from_env().map_err(|_| LocalApiKeyError::Unavailable)?,
        })
    }

    #[cfg(test)]
    pub(crate) fn with_cipher(home: &std::path::Path, cipher: Option<SessionDataCipher>) -> Self {
        Self {
            home: home.to_owned(),
            cipher,
        }
    }

    pub fn list(&self) -> Result<LocalApiKeyInventory, LocalApiKeyError> {
        let _lock = store::lock(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let catalog = store::read(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        Ok(LocalApiKeyInventory {
            keys: catalog
                .keys
                .iter()
                .map(|row| LocalApiKeySummary {
                    id: row.id.clone(),
                    provider_id: row.provider_id.clone(),
                    env_var_name: row.env_var_name.clone(),
                    enabled: row.enabled,
                    redacted_hint: row.redacted_hint.clone(),
                })
                .collect(),
            encryption_available: self.cipher.is_some(),
            managed_auth_active: managed_auth_active(&self.home)?,
        })
    }

    pub fn create(
        &self,
        mut input: LocalApiKeyInput,
    ) -> Result<LocalApiKeySummary, LocalApiKeyError> {
        validation::validate(&mut input)?;
        if managed_auth_active(&self.home)? {
            return Err(LocalApiKeyError::ManagedAuth);
        }
        let cipher = self.cipher.as_ref().ok_or(LocalApiKeyError::MissingKey)?;
        let _lock = store::lock(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let mut catalog = store::read(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        if catalog.keys.len() >= store::MAX_KEYS {
            return Err(LocalApiKeyError::Invalid(
                "Remove a key before adding more than 64 local provider keys.",
            ));
        }
        // One key per provider/env var, so replacing a credential never leaves
        // two sources racing for the same launch env var.
        catalog.keys.retain(|row| {
            row.provider_id != input.provider_id && row.env_var_name != input.env_var_name
        });
        let id = uuid::Uuid::new_v4().to_string();
        let redacted_hint = redact(&input.value);
        let sealed = SealedKey {
            id: id.clone(),
            input: input.clone(),
        };
        let plaintext = serde_json::to_vec(&sealed).map_err(|_| LocalApiKeyError::Unavailable)?;
        let ciphertext =
            encrypt_bytes(cipher, &plaintext).map_err(|_| LocalApiKeyError::Unavailable)?;
        let row = store::Record {
            id: id.clone(),
            provider_id: input.provider_id,
            env_var_name: input.env_var_name,
            enabled: true,
            redacted_hint,
            ciphertext,
        };
        let summary = LocalApiKeySummary {
            id: row.id.clone(),
            provider_id: row.provider_id.clone(),
            env_var_name: row.env_var_name.clone(),
            enabled: row.enabled,
            redacted_hint: row.redacted_hint.clone(),
        };
        catalog.keys.push(row);
        store::write(&self.home, &mut catalog).map_err(|_| LocalApiKeyError::Unavailable)?;
        changed("create");
        Ok(summary)
    }

    pub fn set_enabled(
        &self,
        id: &str,
        enabled: bool,
    ) -> Result<LocalApiKeySummary, LocalApiKeyError> {
        if enabled && managed_auth_active(&self.home)? {
            return Err(LocalApiKeyError::ManagedAuth);
        }
        let _lock = store::lock(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let mut catalog = store::read(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let row = catalog
            .keys
            .iter_mut()
            .find(|row| row.id == id)
            .ok_or(LocalApiKeyError::NotFound)?;
        if enabled {
            // Fail closed: a key that cannot be decrypted is never enabled.
            self.decrypt(row)?;
        }
        row.enabled = enabled;
        let summary = LocalApiKeySummary {
            id: row.id.clone(),
            provider_id: row.provider_id.clone(),
            env_var_name: row.env_var_name.clone(),
            enabled: row.enabled,
            redacted_hint: row.redacted_hint.clone(),
        };
        store::write(&self.home, &mut catalog).map_err(|_| LocalApiKeyError::Unavailable)?;
        changed("toggle");
        Ok(summary)
    }

    pub fn remove(&self, id: &str) -> Result<(), LocalApiKeyError> {
        let _lock = store::lock(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let mut catalog = store::read(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        if !catalog.keys.iter().any(|row| row.id == id) {
            return Err(LocalApiKeyError::NotFound);
        }
        catalog.keys.retain(|row| row.id != id);
        store::write(&self.home, &mut catalog).map_err(|_| LocalApiKeyError::Unavailable)?;
        changed("remove");
        Ok(())
    }

    fn decrypt(&self, row: &store::Record) -> Result<LocalApiKeyInput, LocalApiKeyError> {
        let cipher = self.cipher.as_ref().ok_or(LocalApiKeyError::MissingKey)?;
        let bytes =
            decrypt_bytes(cipher, &row.ciphertext).map_err(|_| LocalApiKeyError::Unavailable)?;
        let mut sealed: SealedKey =
            serde_json::from_slice(&bytes).map_err(|_| LocalApiKeyError::Unavailable)?;
        if sealed.id != row.id
            || sealed.input.provider_id != row.provider_id
            || sealed.input.env_var_name != row.env_var_name
        {
            return Err(LocalApiKeyError::Unavailable);
        }
        validation::validate(&mut sealed.input)?;
        Ok(sealed.input)
    }

    fn profile(&self) -> Result<Option<AgentRuntimeAuthProfile>, LocalApiKeyError> {
        if managed_auth_active(&self.home)? {
            return Ok(None);
        }
        let _lock = store::lock(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let catalog = store::read(&self.home).map_err(|_| LocalApiKeyError::Unavailable)?;
        let mut sources = Vec::new();
        for row in catalog.keys.iter().filter(|row| row.enabled) {
            let input = self.decrypt(row)?;
            sources.push(ResolvedSource::ApiKey(ApiKeyProfile {
                env_var_name: input.env_var_name,
                value: input.value,
            }));
        }
        if sources.is_empty() {
            return Ok(None);
        }
        Ok(Some(AgentRuntimeAuthProfile::Sources(HarnessSources {
            harness_kind: "opencode".into(),
            // Managed revisions are nonnegative; keep local launches in a
            // disjoint namespace so isolated-dir GC cannot collide.
            revision: -catalog.revision,
            sources,
        })))
    }
}

fn managed_auth_active(home: &std::path::Path) -> Result<bool, LocalApiKeyError> {
    route_auth::load_effective_state(home, route_auth::current_server_origin().as_deref())
        .map(|state| state.is_some())
        .map_err(|_| LocalApiKeyError::Unavailable)
}

fn redact(value: &str) -> String {
    let tail = value.chars().rev().take(4).collect::<Vec<_>>();
    format!("••••{}", tail.into_iter().rev().collect::<String>())
}

fn changed(action: &'static str) {
    tracing::info!(
        event = "anyharness.local_api_key.changed",
        action,
        "Local OpenCode provider key settings changed"
    );
}

/// The fallback used by launch/probe resolution when no managed profile applies
/// to OpenCode. A corrupt or undecryptable vault refuses the launch rather than
/// silently running without the key the user configured.
pub(crate) fn launch_profile(
    home: &std::path::Path,
) -> Result<Option<AgentRuntimeAuthProfile>, RouteAuthError> {
    // No vault on this machine is the overwhelmingly common case — never let a
    // missing or malformed data key refuse a launch that has no local keys.
    if std::fs::metadata(home.join("agent-auth/local-api-keys")).is_err() {
        return Ok(None);
    }
    LocalApiKeyManager::from_home(home)
        .and_then(|manager| manager.profile())
        .map_err(|_| RouteAuthError::SelectionIncomplete {
            harness_kind: "opencode".into(),
            detail: "Local provider keys could not be decrypted or read. Check Settings → Agents → OpenCode."
                .into(),
        })
}

/// Whether a readable local vault would supply OpenCode's launch credential.
/// Readiness and launch admission ask this same question so the settings surface
/// cannot show a setup gate for a key the launcher will actually inject. A
/// hosted runtime never consults the vault, and a managed auth document always
/// wins inside [`launch_profile`].
pub(crate) fn provides_credentials(home: &std::path::Path) -> bool {
    if crate::domains::agents::runtime::RuntimeSurface::from_env()
        != crate::domains::agents::runtime::RuntimeSurface::Local
    {
        return false;
    }
    let state = match route_auth::load_effective_state(
        home,
        route_auth::current_server_origin().as_deref(),
    ) {
        Ok(state) => state,
        Err(_) => return false,
    };
    matches!(
        route_auth::resolve_profile(state.as_ref(), "opencode"),
        Ok(crate::domains::agents::route_auth::AgentRuntimeAuthProfile::Native)
    ) && launch_profile(home).is_ok_and(|profile| profile.is_some())
}
