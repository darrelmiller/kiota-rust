use async_trait::async_trait;
use std::collections::HashMap;

use crate::{ParsableFactory, RequestInformation, SerializationWriterFactory};

/// Core trait for executing HTTP requests from generated API clients.
/// Uses `serde_json::Value` as the return type to maintain dyn-compatibility.
#[async_trait]
pub trait RequestAdapter: Send + Sync {
    /// Sends a request and returns the raw response as a JSON value.
    async fn send_raw(
        &self,
        request_info: RequestInformation,
        error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error + Send + Sync>>;

    /// Sends a request that returns a collection as a JSON array.
    async fn send_raw_collection(
        &self,
        request_info: RequestInformation,
        error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error + Send + Sync>>;

    /// Sends a request that returns a primitive string value.
    async fn send_primitive_string(
        &self,
        request_info: RequestInformation,
        error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>>;

    /// Sends a request with no response body.
    async fn send_no_content(
        &self,
        request_info: RequestInformation,
        error_mapping: HashMap<String, ParsableFactory>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Gets the base URL for requests.
    fn get_base_url(&self) -> String;

    /// Sets the base URL for requests. Implementations should use interior mutability.
    fn set_base_url(&self, base_url: &str);

    /// Gets the serialization writer factory.
    fn get_serialization_writer_factory(&self) -> &dyn SerializationWriterFactory;
}

/// Helper for registering serialization/deserialization factories.
pub struct ApiClientBuilder;

impl ApiClientBuilder {
    /// Registers a default serializer factory.
    pub fn register_default_serializer<T: crate::SerializationWriterFactory + Default + 'static>()
    {
        let _factory = T::default();
    }

    /// Registers a default deserializer factory.
    pub fn register_default_deserializer<T: crate::ParseNodeFactory + Default + 'static>() {
        let _factory = T::default();
    }
}
