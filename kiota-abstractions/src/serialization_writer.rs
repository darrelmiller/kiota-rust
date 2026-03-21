use std::collections::HashMap;

/// Trait for serializing values to API requests.
/// Uses concrete types to remain dyn-compatible.
pub trait SerializationWriter: Send + Sync {
    /// Writes a string value.
    fn write_string_value(
        &mut self,
        key: &str,
        value: &Option<String>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes a bool value.
    fn write_bool_value(
        &mut self,
        key: &str,
        value: &Option<bool>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes an i32 value.
    fn write_i32_value(
        &mut self,
        key: &str,
        value: &Option<i32>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes an i64 value.
    fn write_i64_value(
        &mut self,
        key: &str,
        value: &Option<i64>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes an f32 value.
    fn write_f32_value(
        &mut self,
        key: &str,
        value: &Option<f32>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes an f64 value.
    fn write_f64_value(
        &mut self,
        key: &str,
        value: &Option<f64>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes a UUID value.
    fn write_uuid_value(
        &mut self,
        key: &str,
        value: &Option<uuid::Uuid>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes a DateTime value.
    fn write_date_time_value(
        &mut self,
        key: &str,
        value: &Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Writes a byte array value.
    fn write_byte_array_value(
        &mut self,
        key: &str,
        value: &Option<Vec<u8>>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Starts writing an object value. Call end_object when done.
    fn start_object(&mut self, key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// Ends writing an object value.
    fn end_object(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Writes a raw serde_json::Value (for complex/object types).
    fn write_raw_value(
        &mut self,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Writes additional data (untyped key-value pairs).
    fn write_additional_data(
        &mut self,
        value: &HashMap<String, serde_json::Value>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Gets the serialized content as bytes.
    fn get_serialized_content(&self) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>;
}

/// Factory trait for creating serialization writers.
pub trait SerializationWriterFactory: Send + Sync {
    /// Gets the content type this factory produces.
    fn get_valid_content_type(&self) -> &str;

    /// Creates a serialization writer for the given content type.
    fn get_serialization_writer(
        &self,
        content_type: &str,
    ) -> Result<Box<dyn SerializationWriter>, Box<dyn std::error::Error + Send + Sync>>;
}

/// Registry that holds serialization writer factories keyed by content type.
#[derive(Default)]
pub struct SerializationWriterFactoryRegistry {
    factories: HashMap<String, Box<dyn SerializationWriterFactory>>,
}

impl SerializationWriterFactoryRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, factory: Box<dyn SerializationWriterFactory>) {
        let content_type = factory.get_valid_content_type().to_string();
        self.factories.insert(content_type, factory);
    }

    pub fn get_serialization_writer(
        &self,
        content_type: &str,
    ) -> Result<Box<dyn SerializationWriter>, Box<dyn std::error::Error + Send + Sync>> {
        let factory = self
            .factories
            .get(content_type)
            .ok_or_else(|| format!("No factory registered for content type: {content_type}"))?;
        factory.get_serialization_writer(content_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal test SerializationWriter.
    struct TestSerializationWriter;

    impl SerializationWriter for TestSerializationWriter {
        fn write_string_value(&mut self, _: &str, _: &Option<String>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_bool_value(&mut self, _: &str, _: &Option<bool>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_i32_value(&mut self, _: &str, _: &Option<i32>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_i64_value(&mut self, _: &str, _: &Option<i64>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_f32_value(&mut self, _: &str, _: &Option<f32>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_f64_value(&mut self, _: &str, _: &Option<f64>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_uuid_value(&mut self, _: &str, _: &Option<uuid::Uuid>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_date_time_value(&mut self, _: &str, _: &Option<chrono::DateTime<chrono::Utc>>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_byte_array_value(&mut self, _: &str, _: &Option<Vec<u8>>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn start_object(&mut self, _: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn end_object(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_raw_value(&mut self, _: &str, _: &serde_json::Value) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn write_additional_data(&mut self, _: &HashMap<String, serde_json::Value>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> { Ok(()) }
        fn get_serialized_content(&self) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> { Ok(b"{}".to_vec()) }
    }

    struct TestSerializationWriterFactory;

    impl SerializationWriterFactory for TestSerializationWriterFactory {
        fn get_valid_content_type(&self) -> &str {
            "text/plain"
        }
        fn get_serialization_writer(
            &self,
            _content_type: &str,
        ) -> Result<Box<dyn SerializationWriter>, Box<dyn std::error::Error + Send + Sync>> {
            Ok(Box::new(TestSerializationWriter))
        }
    }

    #[test]
    fn registry_register_and_lookup() {
        let mut registry = SerializationWriterFactoryRegistry::new();
        registry.register(Box::new(TestSerializationWriterFactory));
        let writer = registry.get_serialization_writer("text/plain").unwrap();
        let content = writer.get_serialized_content().unwrap();
        assert_eq!(content, b"{}");
    }

    #[test]
    fn registry_missing_content_type_returns_error() {
        let registry = SerializationWriterFactoryRegistry::new();
        let result = registry.get_serialization_writer("application/xml");
        assert!(result.is_err());
        let err = match result {
            Err(e) => e.to_string(),
            Ok(_) => panic!("expected error"),
        };
        assert!(err.contains("application/xml"));
    }

    #[test]
    fn registry_default_is_empty() {
        let registry = SerializationWriterFactoryRegistry::default();
        assert!(registry.get_serialization_writer("text/plain").is_err());
    }
}
