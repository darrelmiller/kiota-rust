//! # Kiota HTTP Reqwest
//!
//! A [reqwest](https://crates.io/crates/reqwest)-based HTTP request adapter
//! for Kiota-generated Rust API clients.

use async_trait::async_trait;
use kiota_abstractions::{
    ParsableFactory, RequestAdapter, RequestInformation, SerializationWriterFactory,
};
use std::collections::HashMap;
use std::sync::RwLock;

/// A `RequestAdapter` implementation backed by reqwest.
pub struct ReqwestRequestAdapter {
    client: reqwest::Client,
    base_url: RwLock<String>,
    authentication_provider: Box<dyn kiota_abstractions::AuthenticationProvider>,
    serialization_writer_factory: Box<dyn SerializationWriterFactory>,
}

impl ReqwestRequestAdapter {
    pub fn new(
        authentication_provider: Box<dyn kiota_abstractions::AuthenticationProvider>,
        serialization_writer_factory: Box<dyn SerializationWriterFactory>,
    ) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: RwLock::new(String::new()),
            authentication_provider,
            serialization_writer_factory,
        }
    }

    fn build_url(&self, request_info: &RequestInformation) -> String {
        let mut url = request_info.url_template.clone();

        // Handle {+key} (reserved expansion) and {key} (simple expansion)
        for (key, value) in &request_info.path_parameters {
            url = url.replace(&format!("{{+{key}}}"), value);
            url = url.replace(&format!("{{{key}}}"), value);
        }

        // Remove query parameter templates like {?key*} or {?key1,key2*}
        if let Some(idx) = url.find("{?") {
            url.truncate(idx);
        }

        // Append query parameters from RequestInformation
        if !request_info.query_parameters.is_empty() {
            let query_string: String = request_info
                .query_parameters
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("&");
            url.push('?');
            url.push_str(&query_string);
        }

        url
    }

    async fn build_request(
        &self,
        request_info: &RequestInformation,
    ) -> Result<reqwest::RequestBuilder, Box<dyn std::error::Error + Send + Sync>> {
        let url = self.build_url(request_info);
        let method = match request_info.http_method {
            kiota_abstractions::Method::GET => reqwest::Method::GET,
            kiota_abstractions::Method::POST => reqwest::Method::POST,
            kiota_abstractions::Method::PUT => reqwest::Method::PUT,
            kiota_abstractions::Method::PATCH => reqwest::Method::PATCH,
            kiota_abstractions::Method::DELETE => reqwest::Method::DELETE,
            kiota_abstractions::Method::OPTIONS => reqwest::Method::OPTIONS,
            kiota_abstractions::Method::HEAD => reqwest::Method::HEAD,
            kiota_abstractions::Method::CONNECT => reqwest::Method::CONNECT,
            kiota_abstractions::Method::TRACE => reqwest::Method::TRACE,
        };

        let mut builder = self.client.request(method, &url);

        for (key, values) in request_info.headers.iter() {
            for value in values {
                builder = builder.header(key, value);
            }
        }

        let token = self
            .authentication_provider
            .authenticate(&url, &HashMap::new())
            .await?;
        if !token.is_empty() {
            builder = builder.header("Authorization", format!("Bearer {token}"));
        }

        if let Some(ref content) = request_info.content {
            builder = builder.body(content.clone());
            if let Some(ref ct) = request_info.content_type {
                builder = builder.header("Content-Type", ct);
            }
        }

        Ok(builder)
    }
}

#[async_trait]
impl RequestAdapter for ReqwestRequestAdapter {
    async fn send_raw(
        &self,
        request_info: RequestInformation,
        _error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error + Send + Sync>> {
        let builder = self.build_request(&request_info).await?;
        let response = builder.send().await?;
        let status = response.status();

        if !status.is_success() {
            return Err(format!("HTTP {status}").into());
        }

        let body = response.bytes().await?;
        if body.is_empty() {
            return Ok(None);
        }
        let value: serde_json::Value = serde_json::from_slice(&body)?;
        Ok(Some(value))
    }

    async fn send_raw_collection(
        &self,
        request_info: RequestInformation,
        _error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error + Send + Sync>> {
        let builder = self.build_request(&request_info).await?;
        let response = builder.send().await?;
        let status = response.status();

        if !status.is_success() {
            return Err(format!("HTTP {status}").into());
        }

        let body = response.bytes().await?;
        let values: Vec<serde_json::Value> = serde_json::from_slice(&body)?;
        Ok(values)
    }

    async fn send_primitive_string(
        &self,
        request_info: RequestInformation,
        _error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        let builder = self.build_request(&request_info).await?;
        let response = builder.send().await?;
        let status = response.status();

        if !status.is_success() {
            return Err(format!("HTTP {status}").into());
        }

        let body = response.text().await?;
        if body.is_empty() {
            return Ok(None);
        }
        Ok(Some(body))
    }

    async fn send_no_content(
        &self,
        request_info: RequestInformation,
        _error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let builder = self.build_request(&request_info).await?;
        let response = builder.send().await?;
        let status = response.status();

        if !status.is_success() {
            return Err(format!("HTTP {status}").into());
        }
        Ok(())
    }

    fn get_base_url(&self) -> String {
        self.base_url.read().unwrap().clone()
    }

    fn set_base_url(&self, base_url: &str) {
        *self.base_url.write().unwrap() = base_url.to_string();
    }

    fn get_serialization_writer_factory(&self) -> &dyn SerializationWriterFactory {
        self.serialization_writer_factory.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kiota_abstractions::{
        AnonymousAuthenticationProvider, Method,
    };

    fn make_adapter() -> ReqwestRequestAdapter {
        ReqwestRequestAdapter::new(
            Box::new(AnonymousAuthenticationProvider),
            Box::new(kiota_serialization_json::JsonSerializationWriterFactory),
        )
    }

    #[test]
    fn build_url_no_params() {
        let adapter = make_adapter();
        let ri = RequestInformation::new(
            Method::GET,
            "https://api.example.com/users".to_string(),
            HashMap::new(),
        );
        assert_eq!(adapter.build_url(&ri), "https://api.example.com/users");
    }

    #[test]
    fn build_url_single_param() {
        let adapter = make_adapter();
        let mut params = HashMap::new();
        params.insert("userId".to_string(), "123".to_string());
        let ri = RequestInformation::new(
            Method::GET,
            "https://api.example.com/users/{userId}".to_string(),
            params,
        );
        assert_eq!(adapter.build_url(&ri), "https://api.example.com/users/123");
    }

    #[test]
    fn build_url_reserved_expansion() {
        let adapter = make_adapter();
        let mut params = HashMap::new();
        params.insert("baseurl".to_string(), "https://httpbin.org".to_string());
        let ri = RequestInformation::new(
            Method::GET,
            "{+baseurl}/get".to_string(),
            params,
        );
        assert_eq!(adapter.build_url(&ri), "https://httpbin.org/get");
    }

    #[test]
    fn build_url_strips_query_template() {
        let adapter = make_adapter();
        let mut params = HashMap::new();
        params.insert("baseurl".to_string(), "https://api.example.com".to_string());
        let ri = RequestInformation::new(
            Method::GET,
            "{+baseurl}/pets{?limit*}".to_string(),
            params,
        );
        assert_eq!(adapter.build_url(&ri), "https://api.example.com/pets");
    }

    #[test]
    fn build_url_appends_query_parameters() {
        let adapter = make_adapter();
        let mut params = HashMap::new();
        params.insert("baseurl".to_string(), "https://api.example.com".to_string());
        let mut ri = RequestInformation::new(
            Method::GET,
            "{+baseurl}/pets{?limit*}".to_string(),
            params,
        );
        ri.query_parameters.insert("limit".to_string(), "10".to_string());
        assert_eq!(adapter.build_url(&ri), "https://api.example.com/pets?limit=10");
    }

    #[test]
    fn build_url_multiple_params() {
        let adapter = make_adapter();
        let mut params = HashMap::new();
        params.insert("org".to_string(), "microsoft".to_string());
        params.insert("repo".to_string(), "kiota".to_string());
        let ri = RequestInformation::new(
            Method::GET,
            "https://api.github.com/repos/{org}/{repo}".to_string(),
            params,
        );
        let url = adapter.build_url(&ri);
        assert_eq!(url, "https://api.github.com/repos/microsoft/kiota");
    }

    #[test]
    fn get_and_set_base_url() {
        let adapter = make_adapter();
        assert!(adapter.get_base_url().is_empty());
        adapter.set_base_url("https://api.example.com");
        assert_eq!(adapter.get_base_url(), "https://api.example.com");
    }

    #[test]
    fn get_serialization_writer_factory_returns_json() {
        let adapter = make_adapter();
        let factory = adapter.get_serialization_writer_factory();
        assert_eq!(factory.get_valid_content_type(), "application/json");
    }

    #[tokio::test]
    async fn build_request_sets_method_and_url() {
        let adapter = make_adapter();
        let ri = RequestInformation::new(
            Method::POST,
            "https://httpbin.org/post".to_string(),
            HashMap::new(),
        );
        let builder = adapter.build_request(&ri).await.unwrap();
        let request = builder.build().unwrap();
        assert_eq!(request.method(), reqwest::Method::POST);
        assert_eq!(request.url().as_str(), "https://httpbin.org/post");
    }

    #[tokio::test]
    async fn build_request_sets_headers() {
        let adapter = make_adapter();
        let mut ri = RequestInformation::new(
            Method::GET,
            "https://httpbin.org/get".to_string(),
            HashMap::new(),
        );
        ri.headers.add("X-Custom", "test-value");
        let builder = adapter.build_request(&ri).await.unwrap();
        let request = builder.build().unwrap();
        assert_eq!(
            request.headers().get("X-Custom").unwrap().to_str().unwrap(),
            "test-value"
        );
    }

    #[tokio::test]
    async fn build_request_anonymous_auth_no_bearer() {
        let adapter = make_adapter();
        let ri = RequestInformation::new(
            Method::GET,
            "https://httpbin.org/get".to_string(),
            HashMap::new(),
        );
        let builder = adapter.build_request(&ri).await.unwrap();
        let request = builder.build().unwrap();
        // Anonymous provider returns empty string, so no Authorization header
        assert!(request.headers().get("Authorization").is_none());
    }

    #[tokio::test]
    async fn build_request_sets_body_and_content_type() {
        let adapter = make_adapter();
        let mut ri = RequestInformation::new(
            Method::POST,
            "https://httpbin.org/post".to_string(),
            HashMap::new(),
        );
        ri.set_stream_content(b"hello world".to_vec(), "text/plain");
        let builder = adapter.build_request(&ri).await.unwrap();
        let request = builder.build().unwrap();
        assert_eq!(
            request
                .headers()
                .get("Content-Type")
                .unwrap()
                .to_str()
                .unwrap(),
            "text/plain"
        );
        let body_bytes = request.body().unwrap().as_bytes().unwrap();
        assert_eq!(body_bytes, b"hello world");
    }

    #[tokio::test]
    async fn build_request_maps_all_http_methods() {
        let adapter = make_adapter();
        let methods = vec![
            (Method::GET, reqwest::Method::GET),
            (Method::POST, reqwest::Method::POST),
            (Method::PUT, reqwest::Method::PUT),
            (Method::PATCH, reqwest::Method::PATCH),
            (Method::DELETE, reqwest::Method::DELETE),
            (Method::OPTIONS, reqwest::Method::OPTIONS),
            (Method::HEAD, reqwest::Method::HEAD),
            (Method::CONNECT, reqwest::Method::CONNECT),
            (Method::TRACE, reqwest::Method::TRACE),
        ];
        for (kiota_method, expected_method) in methods {
            let ri = RequestInformation::new(
                kiota_method,
                "https://httpbin.org/anything".to_string(),
                HashMap::new(),
            );
            let builder = adapter.build_request(&ri).await.unwrap();
            let request = builder.build().unwrap();
            assert_eq!(
                request.method(),
                expected_method,
                "Method mismatch for {kiota_method:?}"
            );
        }
    }
}
