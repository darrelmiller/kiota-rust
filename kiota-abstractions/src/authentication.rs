use async_trait::async_trait;
use std::collections::HashMap;

/// Provides authentication tokens for HTTP requests.
#[async_trait]
pub trait AuthenticationProvider: Send + Sync {
    /// Gets an authentication token for the given URL.
    async fn authenticate(
        &self,
        url: &str,
        additional_authentication_context: &HashMap<String, String>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>;
}

/// An authentication provider that does not provide any authentication.
pub struct AnonymousAuthenticationProvider;

#[async_trait]
impl AuthenticationProvider for AnonymousAuthenticationProvider {
    async fn authenticate(
        &self,
        _url: &str,
        _additional_authentication_context: &HashMap<String, String>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        Ok(String::new())
    }
}

/// An authentication provider that uses an API key.
pub struct ApiKeyAuthenticationProvider {
    api_key: String,
    parameter_name: String,
    location: ApiKeyLocation,
}

/// Where to place the API key.
#[derive(Debug, Clone, Copy)]
pub enum ApiKeyLocation {
    QueryParameter,
    Header,
}

impl ApiKeyAuthenticationProvider {
    pub fn new(api_key: String, parameter_name: String, location: ApiKeyLocation) -> Self {
        Self {
            api_key,
            parameter_name,
            location,
        }
    }

    pub fn parameter_name(&self) -> &str {
        &self.parameter_name
    }

    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    pub fn location(&self) -> ApiKeyLocation {
        self.location
    }
}

#[async_trait]
impl AuthenticationProvider for ApiKeyAuthenticationProvider {
    async fn authenticate(
        &self,
        _url: &str,
        _additional_authentication_context: &HashMap<String, String>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.api_key.clone())
    }
}

/// An authentication provider that uses a pre-acquired Bearer token.
pub struct BearerTokenAuthenticationProvider {
    token: String,
}

impl BearerTokenAuthenticationProvider {
    pub fn new(token: String) -> Self {
        Self { token }
    }
}

#[async_trait]
impl AuthenticationProvider for BearerTokenAuthenticationProvider {
    async fn authenticate(
        &self,
        _url: &str,
        _additional_authentication_context: &HashMap<String, String>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.token.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn anonymous_provider_returns_empty_string() {
        let provider = AnonymousAuthenticationProvider;
        let token = provider
            .authenticate("https://example.com", &HashMap::new())
            .await
            .unwrap();
        assert!(token.is_empty());
    }

    #[tokio::test]
    async fn anonymous_provider_ignores_context() {
        let provider = AnonymousAuthenticationProvider;
        let mut ctx = HashMap::new();
        ctx.insert("claims".to_string(), "some-claims".to_string());
        let token = provider
            .authenticate("https://example.com/resource", &ctx)
            .await
            .unwrap();
        assert!(token.is_empty());
    }

    #[test]
    fn api_key_provider_stores_values() {
        let provider = ApiKeyAuthenticationProvider::new(
            "my-secret-key".to_string(),
            "api_key".to_string(),
            ApiKeyLocation::Header,
        );
        assert_eq!(provider.api_key(), "my-secret-key");
        assert_eq!(provider.parameter_name(), "api_key");
        assert!(matches!(provider.location(), ApiKeyLocation::Header));
    }

    #[test]
    fn api_key_provider_query_location() {
        let provider = ApiKeyAuthenticationProvider::new(
            "key123".to_string(),
            "key".to_string(),
            ApiKeyLocation::QueryParameter,
        );
        assert!(matches!(
            provider.location(),
            ApiKeyLocation::QueryParameter
        ));
    }

    #[tokio::test]
    async fn api_key_provider_returns_key_as_token() {
        let provider = ApiKeyAuthenticationProvider::new(
            "secret-api-key".to_string(),
            "Authorization".to_string(),
            ApiKeyLocation::Header,
        );
        let token = provider
            .authenticate("https://api.example.com", &HashMap::new())
            .await
            .unwrap();
        assert_eq!(token, "secret-api-key");
    }
}
