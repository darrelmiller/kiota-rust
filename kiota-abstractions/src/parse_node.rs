use std::collections::HashMap;

/// Trait for deserialization of values from API responses.
/// All methods use concrete types to maintain dyn-compatibility.
pub trait ParseNode: Send + Sync {
    /// Gets a string value from the node.
    fn get_string_value(&self) -> Option<String>;
    /// Gets a bool value from the node.
    fn get_bool_value(&self) -> Option<bool>;
    /// Gets an i32 value from the node.
    fn get_i32_value(&self) -> Option<i32>;
    /// Gets an i64 value from the node.
    fn get_i64_value(&self) -> Option<i64>;
    /// Gets an f32 value from the node.
    fn get_f32_value(&self) -> Option<f32>;
    /// Gets an f64 value from the node.
    fn get_f64_value(&self) -> Option<f64>;
    /// Gets a UUID value from the node.
    fn get_uuid_value(&self) -> Option<uuid::Uuid>;
    /// Gets a DateTime value from the node.
    fn get_date_time_value(&self) -> Option<chrono::DateTime<chrono::Utc>>;
    /// Gets a Date value from the node.
    fn get_date_value(&self) -> Option<chrono::NaiveDate>;
    /// Gets a Time value from the node.
    fn get_time_value(&self) -> Option<chrono::NaiveTime>;
    /// Gets a Duration value from the node.
    fn get_duration_value(&self) -> Option<chrono::Duration>;
    /// Gets a byte array from the node.
    fn get_byte_array_value(&self) -> Option<Vec<u8>>;

    /// Gets the raw serde_json::Value of this node (for complex/object types).
    fn get_raw_value(&self) -> Option<serde_json::Value>;

    /// Gets a child node by name.
    fn get_child_node(&self, identifier: &str) -> Option<Box<dyn ParseNode>>;

    /// Gets the collection of child nodes (for array values).
    fn get_collection_of_nodes(&self) -> Vec<Box<dyn ParseNode>>;

    /// Gets a collection of string values.
    fn get_collection_of_primitive_string_values(&self) -> Vec<String>;
    /// Gets a collection of i32 values.
    fn get_collection_of_primitive_i32_values(&self) -> Vec<i32>;
    /// Gets a collection of i64 values.
    fn get_collection_of_primitive_i64_values(&self) -> Vec<i64>;
    /// Gets a collection of f64 values.
    fn get_collection_of_primitive_f64_values(&self) -> Vec<f64>;
    /// Gets a collection of bool values.
    fn get_collection_of_primitive_bool_values(&self) -> Vec<bool>;
}

/// Factory trait for creating parse nodes from content.
pub trait ParseNodeFactory: Send + Sync {
    /// Gets the content type this factory handles.
    fn get_valid_content_type(&self) -> &str;

    /// Creates a parse node from raw content.
    fn get_root_parse_node(
        &self,
        content_type: &str,
        content: &[u8],
    ) -> Result<Box<dyn ParseNode>, Box<dyn std::error::Error + Send + Sync>>;
}

/// Registry that holds parse node factories keyed by content type.
#[derive(Default)]
pub struct ParseNodeFactoryRegistry {
    factories: HashMap<String, Box<dyn ParseNodeFactory>>,
}

impl ParseNodeFactoryRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, factory: Box<dyn ParseNodeFactory>) {
        let content_type = factory.get_valid_content_type().to_string();
        self.factories.insert(content_type, factory);
    }

    pub fn get_root_parse_node(
        &self,
        content_type: &str,
        content: &[u8],
    ) -> Result<Box<dyn ParseNode>, Box<dyn std::error::Error + Send + Sync>> {
        let factory = self
            .factories
            .get(content_type)
            .ok_or_else(|| format!("No factory registered for content type: {content_type}"))?;
        factory.get_root_parse_node(content_type, content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal test ParseNode that returns a fixed string.
    struct TestParseNode(String);

    impl ParseNode for TestParseNode {
        fn get_string_value(&self) -> Option<String> {
            Some(self.0.clone())
        }
        fn get_bool_value(&self) -> Option<bool> { None }
        fn get_i32_value(&self) -> Option<i32> { None }
        fn get_i64_value(&self) -> Option<i64> { None }
        fn get_f32_value(&self) -> Option<f32> { None }
        fn get_f64_value(&self) -> Option<f64> { None }
        fn get_uuid_value(&self) -> Option<uuid::Uuid> { None }
        fn get_date_time_value(&self) -> Option<chrono::DateTime<chrono::Utc>> { None }
        fn get_date_value(&self) -> Option<chrono::NaiveDate> { None }
        fn get_time_value(&self) -> Option<chrono::NaiveTime> { None }
        fn get_duration_value(&self) -> Option<chrono::Duration> { None }
        fn get_byte_array_value(&self) -> Option<Vec<u8>> { None }
        fn get_raw_value(&self) -> Option<serde_json::Value> { None }
        fn get_child_node(&self, _: &str) -> Option<Box<dyn ParseNode>> { None }
        fn get_collection_of_nodes(&self) -> Vec<Box<dyn ParseNode>> { vec![] }
        fn get_collection_of_primitive_string_values(&self) -> Vec<String> { vec![] }
        fn get_collection_of_primitive_i32_values(&self) -> Vec<i32> { vec![] }
        fn get_collection_of_primitive_i64_values(&self) -> Vec<i64> { vec![] }
        fn get_collection_of_primitive_f64_values(&self) -> Vec<f64> { vec![] }
        fn get_collection_of_primitive_bool_values(&self) -> Vec<bool> { vec![] }
    }

    struct TestParseNodeFactory;

    impl ParseNodeFactory for TestParseNodeFactory {
        fn get_valid_content_type(&self) -> &str {
            "text/plain"
        }
        fn get_root_parse_node(
            &self,
            _content_type: &str,
            content: &[u8],
        ) -> Result<Box<dyn ParseNode>, Box<dyn std::error::Error + Send + Sync>> {
            let s = String::from_utf8_lossy(content).to_string();
            Ok(Box::new(TestParseNode(s)))
        }
    }

    #[test]
    fn registry_register_and_lookup() {
        let mut registry = ParseNodeFactoryRegistry::new();
        registry.register(Box::new(TestParseNodeFactory));
        let node = registry
            .get_root_parse_node("text/plain", b"hello")
            .unwrap();
        assert_eq!(node.get_string_value().unwrap(), "hello");
    }

    #[test]
    fn registry_missing_content_type_returns_error() {
        let registry = ParseNodeFactoryRegistry::new();
        let result = registry.get_root_parse_node("application/xml", b"<root/>");
        assert!(result.is_err());
        let err = match result {
            Err(e) => e.to_string(),
            Ok(_) => panic!("expected error"),
        };
        assert!(err.contains("application/xml"));
    }

    #[test]
    fn registry_default_is_empty() {
        let registry = ParseNodeFactoryRegistry::default();
        assert!(registry.get_root_parse_node("text/plain", b"x").is_err());
    }

    #[test]
    fn registry_overwrites_same_content_type() {
        let mut registry = ParseNodeFactoryRegistry::new();
        registry.register(Box::new(TestParseNodeFactory));
        registry.register(Box::new(TestParseNodeFactory));
        // Should not panic — second registration replaces first
        let node = registry
            .get_root_parse_node("text/plain", b"test")
            .unwrap();
        assert_eq!(node.get_string_value().unwrap(), "test");
    }
}
