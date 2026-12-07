//! Readiness tests for the standalone desktop's encrypted OpenCode key vault.

use std::ffi::OsString;

use super::*;
use crate::app::test_support::lock_env_blocking;
use crate::domains::agents::local_api_keys::{model::LocalApiKeyInput, LocalApiKeyManager};
use crate::domains::agents::registry::built_in_registry;
use crate::domains::sessions::mcp_bindings::crypto::{SessionDataCipher, DATA_KEY_ENV_VAR};
use crate::integrations::agent_cli::executable::make_executable;

const LOCAL_VAULT_TEST_KEY: &str = "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=";

struct EnvVarGuard {
    name: &'static str,
    original: Option<OsString>,
}

impl EnvVarGuard {
    fn set_str(name: &'static str, value: &str) -> Self {
        let original = std::env::var_os(name);
        std::env::set_var(name, value);
        Self { name, original }
    }

    fn remove(name: &'static str) -> Self {
        let original = std::env::var_os(name);
        std::env::remove_var(name);
        Self { name, original }
    }
}

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        match self.original.take() {
            Some(value) => std::env::set_var(self.name, value),
            None => std::env::remove_var(self.name),
        }
    }
}

fn make_temp_dir(prefix: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("{prefix}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&path).expect("create temp dir");
    path
}

#[test]
fn opencode_local_vault_clears_the_credential_gap_on_read_and_launch() {
    // The standalone desktop's local key vault is a real launch credential.
    // Readiness must agree with `resolve_profile_for_launch`, or Home sees no
    // ready agent and pins the user to "Finish agent setup" even though the
    // key they configured would be injected at spawn.
    let _env = lock_env_blocking();
    let registry = built_in_registry();
    let opencode = registry
        .into_iter()
        .find(|descriptor| descriptor.kind == AgentKind::OpenCode)
        .expect("missing OpenCode descriptor");
    let runtime_home = make_temp_dir("anyharness-opencode-local-vault");
    let bin = runtime_home.join("opencode-acp");
    std::fs::write(&bin, "#!/bin/sh\nexit 0\n").expect("write override binary");
    make_executable(&bin).expect("make override binary executable");
    let _program_guard = EnvVarGuard::set_str(
        "ANYHARNESS_OPENCODE_AGENT_PROGRAM",
        bin.to_str().expect("utf8 program path"),
    );
    let empty_home = make_temp_dir("anyharness-opencode-local-vault-home");
    let _home_guard = EnvVarGuard::set_str("HOME", empty_home.to_str().expect("utf8 home path"));
    let _openai_guard = EnvVarGuard::remove("OPENAI_API_KEY");
    let _anthropic_guard = EnvVarGuard::remove("ANTHROPIC_API_KEY");
    let _anthropic_token_guard = EnvVarGuard::remove("ANTHROPIC_AUTH_TOKEN");
    let _gemini_guard = EnvVarGuard::remove("GEMINI_API_KEY");
    let _google_guard = EnvVarGuard::remove("GOOGLE_API_KEY");
    let _data_key_guard = EnvVarGuard::set_str(DATA_KEY_ENV_VAR, LOCAL_VAULT_TEST_KEY);

    let cipher = SessionDataCipher::from_env_value(LOCAL_VAULT_TEST_KEY).expect("valid test key");
    let manager = LocalApiKeyManager::with_cipher(&runtime_home, Some(cipher));
    manager
        .create(LocalApiKeyInput {
            provider_id: "opencode".into(),
            env_var_name: "OPENCODE_API_KEY".into(),
            value: "sk-local-test-1234".into(),
        })
        .expect("create local key");

    let settings = resolve_agent(&opencode, &runtime_home);
    assert_eq!(
        settings.status,
        ResolvedAgentStatus::Ready,
        "a saved local key must clear the read-surface credential gap"
    );
    assert_eq!(
        settings.credential_state,
        CredentialState::ReadyViaLocalAuth
    );
    assert!(
        !settings.credentials_from_route,
        "local vault readiness is not a managed route"
    );

    let launch = resolve_launch_agent(&opencode, &runtime_home, &BTreeMap::new());
    assert_eq!(launch.status, ResolvedAgentStatus::Ready);

    let _ = std::fs::remove_dir_all(runtime_home);
    let _ = std::fs::remove_dir_all(empty_home);
}

#[test]
fn cloud_surface_never_reads_the_local_vault() {
    let _env = lock_env_blocking();
    let registry = built_in_registry();
    let opencode = registry
        .into_iter()
        .find(|descriptor| descriptor.kind == AgentKind::OpenCode)
        .expect("missing OpenCode descriptor");
    let runtime_home = make_temp_dir("anyharness-opencode-cloud-vault");
    let bin = runtime_home.join("opencode-acp");
    std::fs::write(&bin, "#!/bin/sh\nexit 0\n").expect("write override binary");
    make_executable(&bin).expect("make override binary executable");
    let _program_guard = EnvVarGuard::set_str(
        "ANYHARNESS_OPENCODE_AGENT_PROGRAM",
        bin.to_str().expect("utf8 program path"),
    );
    let empty_home = make_temp_dir("anyharness-opencode-cloud-home");
    let _home_guard = EnvVarGuard::set_str("HOME", empty_home.to_str().expect("utf8 home path"));
    let _openai_guard = EnvVarGuard::remove("OPENAI_API_KEY");
    let _anthropic_guard = EnvVarGuard::remove("ANTHROPIC_API_KEY");
    let _anthropic_token_guard = EnvVarGuard::remove("ANTHROPIC_AUTH_TOKEN");
    let _gemini_guard = EnvVarGuard::remove("GEMINI_API_KEY");
    let _google_guard = EnvVarGuard::remove("GOOGLE_API_KEY");
    let _data_key_guard = EnvVarGuard::set_str(DATA_KEY_ENV_VAR, LOCAL_VAULT_TEST_KEY);
    let _surface_guard = EnvVarGuard::set_str(
        crate::domains::agents::runtime::ANYHARNESS_RUNTIME_SURFACE_ENV,
        "cloud",
    );

    let cipher = SessionDataCipher::from_env_value(LOCAL_VAULT_TEST_KEY).expect("valid test key");
    let manager = LocalApiKeyManager::with_cipher(&runtime_home, Some(cipher));
    manager
        .create(LocalApiKeyInput {
            provider_id: "opencode".into(),
            env_var_name: "OPENCODE_API_KEY".into(),
            value: "sk-local-test-1234".into(),
        })
        .expect("create local key");

    let settings = resolve_agent(&opencode, &runtime_home);
    assert_eq!(
        settings.status,
        ResolvedAgentStatus::CredentialsRequired,
        "a hosted runtime must not inherit desktop-local keys"
    );

    let _ = std::fs::remove_dir_all(runtime_home);
    let _ = std::fs::remove_dir_all(empty_home);
}
