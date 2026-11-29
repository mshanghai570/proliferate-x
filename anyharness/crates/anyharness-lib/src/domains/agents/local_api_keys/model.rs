use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocalApiKeyInput {
    pub provider_id: String,
    pub env_var_name: String,
    pub value: String,
}

/// Secrets must not be printable, even through a test panic.
impl fmt::Debug for LocalApiKeyInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LocalApiKeyInput")
            .field("providerId", &self.provider_id)
            .field("envVarName", &self.env_var_name)
            .field("value", &"••••")
            .finish()
    }
}

#[derive(Clone, Debug)]
pub struct LocalApiKeySummary {
    pub id: String,
    pub provider_id: String,
    pub env_var_name: String,
    pub enabled: bool,
    pub redacted_hint: String,
}

#[derive(Clone, Debug)]
pub struct LocalApiKeyInventory {
    pub keys: Vec<LocalApiKeySummary>,
    pub encryption_available: bool,
    pub managed_auth_active: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SealedKey {
    pub id: String,
    pub input: LocalApiKeyInput,
}
