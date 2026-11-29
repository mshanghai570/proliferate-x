use super::model::LocalApiKeyInput;
use super::LocalApiKeyError;

pub(super) fn validate(input: &mut LocalApiKeyInput) -> Result<(), LocalApiKeyError> {
    let invalid = LocalApiKeyError::Invalid;
    input.provider_id = input.provider_id.trim().to_owned();
    input.env_var_name = input.env_var_name.trim().to_owned();
    input.value = input.value.trim().to_owned();

    let provider_ok = !input.provider_id.is_empty()
        && input.provider_id.len() <= 100
        && input
            .provider_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if !provider_ok {
        return Err(invalid(
            "Use a provider id with letters, numbers, '-', '_' or '.'.",
        ));
    }

    // Mirror the picker's key-shaped rule: a single pasted secret must land in
    // a credential variable, never in a sibling resource name/region/project
    // variable (azure -> AZURE_RESOURCE_NAME vs AZURE_API_KEY).
    const SECRET_SUFFIXES: [&str; 4] = ["_API_KEY", "_KEY", "_TOKEN", "_PAT"];
    let env_var_ok = !input.env_var_name.is_empty()
        && input.env_var_name.len() <= 128
        && input
            .env_var_name
            .starts_with(|c: char| c.is_ascii_uppercase())
        && input
            .env_var_name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && SECRET_SUFFIXES
            .iter()
            .any(|suffix| input.env_var_name.ends_with(suffix));
    if !env_var_ok {
        return Err(invalid(
            "The environment variable must be an uppercase key name such as ANTHROPIC_API_KEY.",
        ));
    }

    if input.value.is_empty() || input.value.len() > 16_384 {
        return Err(invalid("Enter an API key of at most 16 KiB."));
    }
    if input.value.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
        return Err(invalid(
            "Enter an API key without line breaks or null characters.",
        ));
    }
    if input.value.contains("{env:") || input.value.contains("{file:") {
        return Err(invalid(
            "Environment and file substitutions are not supported.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> LocalApiKeyInput {
        LocalApiKeyInput {
            provider_id: "anthropic".into(),
            env_var_name: "ANTHROPIC_API_KEY".into(),
            value: "sk-test-1234".into(),
        }
    }

    #[test]
    fn accepts_registry_shaped_values() {
        let mut value = input();
        validate(&mut value).expect("valid key");
        assert_eq!(value.value, "sk-test-1234");
    }

    #[test]
    fn refuses_non_key_env_vars() {
        let mut value = input();
        value.env_var_name = "AZURE_RESOURCE_NAME".into();
        assert!(validate(&mut value).is_err());
    }

    #[test]
    fn accepts_other_credential_shaped_env_vars() {
        let mut value = input();
        value.env_var_name = "ANTHROPIC_AUTH_TOKEN".into();
        validate(&mut value).expect("token-shaped key");
    }

    #[test]
    fn refuses_substitutions_and_multiline_keys() {
        let mut value = input();
        value.value = "{env:OTHER}\n".into();
        assert!(validate(&mut value).is_err());
    }
}
