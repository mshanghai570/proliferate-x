use super::model::LocalApiKeyInput;
use super::{launch_profile, provides_credentials, LocalApiKeyError, LocalApiKeyManager};
use crate::app::test_support::lock_env;
use crate::domains::agents::route_auth::profile::ResolvedSource;
use crate::domains::agents::route_auth::test_support::TempHome;
use crate::domains::agents::route_auth::{
    apply_state_file, state::HarnessAuth, state::STATE_VERSION, AgentAuthState,
    AgentRuntimeAuthProfile,
};
use crate::domains::sessions::mcp_bindings::crypto::{SessionDataCipher, DATA_KEY_ENV_VAR};

const TEST_KEY: &str = "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=";

fn cipher() -> SessionDataCipher {
    SessionDataCipher::from_env_value(TEST_KEY).expect("valid test key")
}

/// The launch seam reads the same process data key the desktop runtime is
/// started with. Hold the crate-wide env lock so these tests cannot race other
/// env-sensitive tests in a shared-process run.
async fn with_data_key<T>(action: impl FnOnce() -> T) -> T {
    struct RestoreDataKey(Option<std::ffi::OsString>);
    impl Drop for RestoreDataKey {
        fn drop(&mut self) {
            match self.0.take() {
                Some(value) => std::env::set_var(DATA_KEY_ENV_VAR, value),
                None => std::env::remove_var(DATA_KEY_ENV_VAR),
            }
        }
    }

    let _guard = lock_env().await;
    let _restore = RestoreDataKey(std::env::var_os(DATA_KEY_ENV_VAR));
    std::env::set_var(DATA_KEY_ENV_VAR, TEST_KEY);
    action()
}

fn input() -> LocalApiKeyInput {
    LocalApiKeyInput {
        provider_id: "anthropic".into(),
        env_var_name: "ANTHROPIC_API_KEY".into(),
        value: "sk-ant-test-1234".into(),
    }
}

#[test]
fn create_encrypts_and_lists_metadata_only() {
    let home = TempHome::new("local-api-keys");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    let summary = manager.create(input()).expect("create");

    assert_eq!(summary.provider_id, "anthropic");
    assert!(summary.redacted_hint.ends_with("1234"));
    let inventory = manager.list().expect("list");
    assert!(inventory.encryption_available);
    assert!(!inventory.managed_auth_active);
    assert_eq!(inventory.keys.len(), 1);

    let raw = std::fs::read_to_string(home.path().join("agent-auth/local-api-keys/keys.json"))
        .expect("vault file");
    assert!(!raw.contains("sk-ant-test-1234"));
}

#[tokio::test]
async fn launch_profile_delivers_the_key_as_an_api_key_env() {
    let home = TempHome::new("local-api-keys");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    manager.create(input()).expect("create");

    let profile = with_data_key(|| launch_profile(home.path()))
        .await
        .expect("profile")
        .expect("sources");
    assert!(with_data_key(|| provides_credentials(home.path())).await);
    let AgentRuntimeAuthProfile::Sources(sources) = profile else {
        panic!("expected local api key sources");
    };
    assert_eq!(sources.harness_kind, "opencode");
    assert!(
        sources.revision < 0,
        "local revisions stay disjoint from managed"
    );
    let [ResolvedSource::ApiKey(key)] = sources.sources.as_slice() else {
        panic!("expected one api key source");
    };
    assert_eq!(key.env_var_name, "ANTHROPIC_API_KEY");
    assert_eq!(key.value, "sk-ant-test-1234");
}

#[tokio::test]
async fn launch_resolution_uses_the_local_vault_only_for_opencode() {
    let home = TempHome::new("local-api-keys");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    manager.create(input()).expect("create");

    let (profile, native) = with_data_key(|| {
        (
            crate::domains::agents::route_auth::resolve_profile_for_launch(
                home.path(),
                None,
                "opencode",
            )
            .expect("opencode profile"),
            crate::domains::agents::route_auth::resolve_profile_for_launch(
                home.path(),
                None,
                "claude",
            )
            .expect("claude profile"),
        )
    })
    .await;
    assert!(matches!(profile, AgentRuntimeAuthProfile::Sources(_)));
    assert!(matches!(native, AgentRuntimeAuthProfile::Native));
}

#[tokio::test]
async fn replacing_a_provider_swaps_the_credential_in_one_step() {
    let home = TempHome::new("local-api-keys");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    manager.create(input()).expect("create");
    let mut replacement = input();
    replacement.value = "sk-ant-replacement-9876".into();
    manager.create(replacement).expect("replace");

    let inventory = manager.list().expect("list");
    assert_eq!(inventory.keys.len(), 1);
    let profile = with_data_key(|| launch_profile(home.path()))
        .await
        .expect("profile")
        .expect("sources");
    let AgentRuntimeAuthProfile::Sources(sources) = profile else {
        panic!("expected sources");
    };
    let [ResolvedSource::ApiKey(key)] = sources.sources.as_slice() else {
        panic!("expected one api key");
    };
    assert_eq!(key.value, "sk-ant-replacement-9876");
}

#[test]
fn missing_key_refuses_create_and_disabled_entries_need_no_decryption() {
    let home = TempHome::new("local-api-keys");
    let with_key = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    let summary = with_key.create(input()).expect("create");
    let without_key = LocalApiKeyManager::with_cipher(home.path(), None);

    assert!(matches!(
        without_key.create(input()),
        Err(LocalApiKeyError::MissingKey)
    ));
    without_key
        .set_enabled(&summary.id, false)
        .expect("disable without key");
    without_key.remove(&summary.id).expect("remove without key");
}

#[tokio::test]
async fn corrupt_key_refuses_launch() {
    let home = TempHome::new("local-api-keys");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    manager.create(input()).expect("create");
    let path = home.path().join("agent-auth/local-api-keys/keys.json");
    let raw = std::fs::read_to_string(&path).expect("read");
    std::fs::write(&path, raw.replace("\"v1:", "\"corrupt:\"")).expect("tamper");
    assert!(with_data_key(|| launch_profile(home.path())).await.is_err());
}

#[tokio::test]
async fn managed_state_takes_precedence_over_local_keys() {
    let home = TempHome::new("local-api-keys");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    manager.create(input()).expect("create local key");
    assert!(with_data_key(|| launch_profile(home.path()))
        .await
        .expect("profile")
        .is_some());

    apply_state_file(
        home.path(),
        &AgentAuthState {
            version: STATE_VERSION,
            revision: 2,
            user_id: None,
            issuing_server_origin: None,
            harnesses: vec![HarnessAuth {
                harness_kind: "opencode".into(),
                sources: Vec::new(),
                settings: None,
            }],
        },
    )
    .expect("apply managed state");
    assert!(with_data_key(|| launch_profile(home.path()))
        .await
        .expect("profile")
        .is_none());
    assert!(!with_data_key(|| provides_credentials(home.path())).await);
    assert!(matches!(
        manager.create(input()),
        Err(LocalApiKeyError::ManagedAuth)
    ));
}

#[test]
fn managed_state_blocks_new_local_keys() {
    let home = TempHome::new("local-api-keys");
    apply_state_file(
        home.path(),
        &AgentAuthState {
            version: STATE_VERSION,
            revision: 1,
            user_id: None,
            issuing_server_origin: None,
            harnesses: vec![HarnessAuth {
                harness_kind: "opencode".into(),
                sources: Vec::new(),
                settings: None,
            }],
        },
    )
    .expect("apply managed state");
    let manager = LocalApiKeyManager::with_cipher(home.path(), Some(cipher()));
    assert!(matches!(
        manager.create(input()),
        Err(LocalApiKeyError::ManagedAuth)
    ));
}
