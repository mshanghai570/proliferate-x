use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A built-in provider's API key saved in the runtime-local encrypted vault.
/// `value` is write-only: it is never returned by any read endpoint.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateLocalApiKeyRequest {
    pub provider_id: String,
    pub env_var_name: String,
    pub value: String,
}

/// A key must never reach a log through `Debug`.
impl std::fmt::Debug for CreateLocalApiKeyRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateLocalApiKeyRequest")
            .field("providerId", &self.provider_id)
            .field("envVarName", &self.env_var_name)
            .field("value", &"••••")
            .finish()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocalApiKeySummary {
    pub id: String,
    pub provider_id: String,
    pub env_var_name: String,
    pub enabled: bool,
    pub redacted_hint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocalApiKeysResponse {
    pub keys: Vec<LocalApiKeySummary>,
    pub encryption_available: bool,
    pub managed_auth_active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetLocalApiKeyEnabledRequest {
    pub enabled: bool,
}
