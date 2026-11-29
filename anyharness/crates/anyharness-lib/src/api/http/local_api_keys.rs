//! Runtime-owner endpoints for OpenCode's local encrypted provider keys.
//!
//! These choices are machine-local. A workspace JWT (a model-gateway user
//! claim) can never read or write them, and no response echoes a credential.

use super::{blocking::run_blocking, error::ApiError};
use crate::{
    api::auth::AuthContext,
    app::AppState,
    domains::agents::{
        launch_probe::{LaunchProbeService, PokeReason},
        local_api_keys::{model::LocalApiKeyInput, LocalApiKeyError, LocalApiKeyManager},
    },
};
use anyharness_contract::v1::local_api_keys::{
    CreateLocalApiKeyRequest, LocalApiKeySummary, LocalApiKeysResponse,
    SetLocalApiKeyEnabledRequest,
};
use axum::{
    extract::{rejection::JsonRejection, Path, State},
    http::StatusCode,
    Extension, Json,
};

fn authorize(auth: &AuthContext) -> Result<(), ApiError> {
    // A standalone desktop runs its sidecar without a bearer token, so the
    // owner is the loopback caller (`Unauthenticated`). A token-protected
    // runtime only accepts its worker; a workspace JWT is never an owner.
    if matches!(auth, AuthContext::Worker | AuthContext::Unauthenticated) {
        return Ok(());
    }
    Err(ApiError::forbidden(
        "Local provider keys require runtime owner access.",
        "LOCAL_API_KEY_FORBIDDEN",
    ))
}

fn unavailable() -> ApiError {
    ApiError::service_unavailable(
        "Local provider keys could not be accessed. Restart the desktop app and try again.",
        "LOCAL_API_KEY_UNAVAILABLE",
    )
}

fn map_error(error: LocalApiKeyError) -> ApiError {
    match error {
        LocalApiKeyError::Invalid(_) => {
            ApiError::bad_request(error.to_string(), "LOCAL_API_KEY_INVALID")
        }
        LocalApiKeyError::NotFound => {
            ApiError::not_found(error.to_string(), "LOCAL_API_KEY_NOT_FOUND")
        }
        LocalApiKeyError::ManagedAuth => ApiError::conflict(
            "Managed authentication is active. Local keys are paused while that profile is applied.",
            "LOCAL_API_KEY_MANAGED_AUTH",
        ),
        LocalApiKeyError::MissingKey => ApiError::service_unavailable(
            "Restart the desktop app to restore its encryption key.",
            "LOCAL_API_KEY_MISSING_KEY",
        ),
        LocalApiKeyError::Unavailable => unavailable(),
    }
}

fn summary(
    row: crate::domains::agents::local_api_keys::model::LocalApiKeySummary,
) -> LocalApiKeySummary {
    LocalApiKeySummary {
        id: row.id,
        provider_id: row.provider_id,
        env_var_name: row.env_var_name,
        enabled: row.enabled,
        redacted_hint: row.redacted_hint,
    }
}

fn poke(state: &AppState) {
    LaunchProbeService::poke_harnesses_optional(
        &state.automatic_poke_engine,
        &["opencode".into()],
        PokeReason::AuthApplied,
    );
}

#[utoipa::path(
    get,
    operation_id = "list_local_api_keys",
    path = "/v1/agent-auth/local-api-keys",
    responses((status = 200, body = LocalApiKeysResponse)),
    tag = "agent-auth"
)]
pub async fn list(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
) -> Result<Json<LocalApiKeysResponse>, ApiError> {
    authorize(&auth)?;
    let home = state.runtime_home.clone();
    let inventory = run_blocking("local_api_keys_list", move || {
        LocalApiKeyManager::from_home(&home)?.list()
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(map_error)?;
    Ok(Json(LocalApiKeysResponse {
        keys: inventory.keys.into_iter().map(summary).collect(),
        encryption_available: inventory.encryption_available,
        managed_auth_active: inventory.managed_auth_active,
    }))
}

#[utoipa::path(
    post,
    operation_id = "create_local_api_key",
    path = "/v1/agent-auth/local-api-keys",
    request_body = CreateLocalApiKeyRequest,
    responses((status = 201, body = LocalApiKeySummary)),
    tag = "agent-auth"
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
    body: Result<Json<CreateLocalApiKeyRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<LocalApiKeySummary>), ApiError> {
    authorize(&auth)?;
    let Json(body) = body.map_err(|_| {
        ApiError::bad_request("Enter a valid local provider key.", "LOCAL_API_KEY_INVALID")
    })?;
    let input = LocalApiKeyInput {
        provider_id: body.provider_id,
        env_var_name: body.env_var_name,
        value: body.value,
    };
    let home = state.runtime_home.clone();
    let row = run_blocking("local_api_key_create", move || {
        LocalApiKeyManager::from_home(&home)?.create(input)
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(map_error)?;
    poke(&state);
    Ok((StatusCode::CREATED, Json(summary(row))))
}

#[utoipa::path(
    patch,
    operation_id = "set_local_api_key_enabled",
    path = "/v1/agent-auth/local-api-keys/{id}",
    params(("id" = String, Path)),
    request_body = SetLocalApiKeyEnabledRequest,
    responses((status = 200, body = LocalApiKeySummary)),
    tag = "agent-auth"
)]
pub async fn set_enabled(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<String>,
    body: Result<Json<SetLocalApiKeyEnabledRequest>, JsonRejection>,
) -> Result<Json<LocalApiKeySummary>, ApiError> {
    authorize(&auth)?;
    let Json(body) = body.map_err(|_| {
        ApiError::bad_request(
            "Choose whether the key is enabled.",
            "LOCAL_API_KEY_INVALID",
        )
    })?;
    let home = state.runtime_home.clone();
    let row = run_blocking("local_api_key_toggle", move || {
        LocalApiKeyManager::from_home(&home)?.set_enabled(&id, body.enabled)
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(map_error)?;
    poke(&state);
    Ok(Json(summary(row)))
}

#[utoipa::path(
    delete,
    operation_id = "remove_local_api_key",
    path = "/v1/agent-auth/local-api-keys/{id}",
    params(("id" = String, Path)),
    responses((status = 204)),
    tag = "agent-auth"
)]
pub async fn remove(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    authorize(&auth)?;
    let home = state.runtime_home.clone();
    run_blocking("local_api_key_remove", move || {
        LocalApiKeyManager::from_home(&home)?.remove(&id)
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(map_error)?;
    poke(&state);
    Ok(StatusCode::NO_CONTENT)
}
