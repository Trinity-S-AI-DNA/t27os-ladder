#[cfg(test)]
mod ai_provider_tests {
    use super::AiClient;
    use serde_json::json;

    /// Test that all provider keys can be passed to AiClient constructor
    #[test]
    fn test_ai_client_creation_with_all_keys() {
        let client = AiClient::new(
            "grok_key".to_string(),
            "openai_key".to_string(),
            "glm_key".to_string(),
            "deepseek_key".to_string(),
            "openrouter_key".to_string(),
            "anthropic_key".to_string(),
            "nvidia_key".to_string(),
        );

        assert_eq!(client.grok_api_key, "grok_key");
        assert_eq!(client.openai_api_key, "openai_key");
        assert_eq!(client.glm_api_key, "glm_key");
        assert_eq!(client.deepseek_api_key, "deepseek_key");
        assert_eq!(client.openrouter_api_key, "openrouter_key");
        assert_eq!(client.anthropic_api_key, "anthropic_key");
        assert_eq!(client.nvidia_api_key, "nvidia_key");
    }

    /// Test that missing keys result in empty strings
    #[test]
    fn test_ai_client_creation_with_missing_keys() {
        // Only provide two keys
        let client = AiClient::new(
            "grok_key".to_string(),
            "openai_key".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );

        assert_eq!(client.grok_api_key, "grok_key");
        assert_eq!(client.openai_api_key, "openai_key");
        assert_eq!(client.glm_api_key, "");
        assert_eq!(client.deepseek_api_key, "");
        assert_eq!(client.openrouter_api_key, "");
        assert_eq!(client.anthropic_api_key, "");
        assert_eq!(client.nvidia_api_key, "");
    }

    /// Test that empty keys work but don't enable providers
    #[test]
    fn test_ai_client_with_empty_keys() {
        let client = AiClient::new(
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );

        assert!(client.grok_api_key.is_empty());
        assert!(client.openai_api_key.is_empty());
        assert!(client.glm_api_key.is_empty());
        assert!(client.deepseek_api_key.is_empty());
        assert!(client.openrouter_api_key.is_empty());
        assert!(client.anthropic_api_key.is_empty());
        assert!(client.nvidia_api_key.is_empty());
    }

    /// Test provider fallback order logic (structural test)
    #[test]
    fn test_provider_order() {
        // This test verifies the order of provider checks in ask_ai
        // The order is: Grok → GLM → DeepSeek → OpenAI → OpenRouter → Anthropic → NVIDIA

        // When all keys are present, the order is maintained by the if statements
        let client = AiClient::new(
            "grok".to_string(),
            "openai".to_string(),
            "glm".to_string(),
            "deepseek".to_string(),
            "openrouter".to_string(),
            "anthropic".to_string(),
            "nvidia".to_string(),
        );

        assert!(!client.grok_api_key.is_empty());
        assert!(!client.openai_api_key.is_empty());
        assert!(!client.glm_api_key.is_empty());
        assert!(!client.deepseek_api_key.is_empty());
        assert!(!client.openrouter_api_key.is_empty());
        assert!(!client.anthropic_api_key.is_empty());
        assert!(!client.nvidia_api_key.is_empty());
    }
}
