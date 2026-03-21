//! # Kiota Serialization JSON
//!
//! JSON serialization and deserialization support for Kiota-generated Rust API clients,
//! backed by [serde_json](https://crates.io/crates/serde_json).

mod parse_node;
mod serialization_writer;

pub use parse_node::JsonParseNode;
pub use serialization_writer::JsonSerializationWriter;

/// Factory for creating JSON parse nodes.
#[derive(Default)]
pub struct JsonParseNodeFactory;

impl kiota_abstractions::ParseNodeFactory for JsonParseNodeFactory {
    fn get_valid_content_type(&self) -> &str {
        "application/json"
    }

    fn get_root_parse_node(
        &self,
        _content_type: &str,
        content: &[u8],
    ) -> Result<Box<dyn kiota_abstractions::ParseNode>, Box<dyn std::error::Error + Send + Sync>>
    {
        let value: serde_json::Value = serde_json::from_slice(content)?;
        Ok(Box::new(JsonParseNode::new(value)))
    }
}

/// Factory for creating JSON serialization writers.
#[derive(Default)]
pub struct JsonSerializationWriterFactory;

impl kiota_abstractions::SerializationWriterFactory for JsonSerializationWriterFactory {
    fn get_valid_content_type(&self) -> &str {
        "application/json"
    }

    fn get_serialization_writer(
        &self,
        _content_type: &str,
    ) -> Result<
        Box<dyn kiota_abstractions::SerializationWriter>,
        Box<dyn std::error::Error + Send + Sync>,
    > {
        Ok(Box::new(JsonSerializationWriter::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kiota_abstractions::{ParseNodeFactory, SerializationWriterFactory};

    // --- JsonParseNodeFactory ---

    #[test]
    fn parse_factory_content_type() {
        let factory = JsonParseNodeFactory;
        assert_eq!(factory.get_valid_content_type(), "application/json");
    }

    #[test]
    fn parse_factory_creates_node_from_json_bytes() {
        let factory = JsonParseNodeFactory;
        let json = br#"{"name": "Alice"}"#;
        let node = factory
            .get_root_parse_node("application/json", json)
            .unwrap();
        let child = node.get_child_node("name").unwrap();
        assert_eq!(child.get_string_value().unwrap(), "Alice");
    }

    #[test]
    fn parse_factory_creates_node_from_string_json() {
        let factory = JsonParseNodeFactory;
        let json = br#""hello""#;
        let node = factory
            .get_root_parse_node("application/json", json)
            .unwrap();
        assert_eq!(node.get_string_value().unwrap(), "hello");
    }

    #[test]
    fn parse_factory_creates_node_from_number_json() {
        let factory = JsonParseNodeFactory;
        let json = b"42";
        let node = factory
            .get_root_parse_node("application/json", json)
            .unwrap();
        assert_eq!(node.get_i32_value().unwrap(), 42);
    }

    #[test]
    fn parse_factory_creates_node_from_array_json() {
        let factory = JsonParseNodeFactory;
        let json = b"[1, 2, 3]";
        let node = factory
            .get_root_parse_node("application/json", json)
            .unwrap();
        let values = node.get_collection_of_primitive_i32_values();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn parse_factory_returns_error_on_invalid_json() {
        let factory = JsonParseNodeFactory;
        let result = factory.get_root_parse_node("application/json", b"not json {{{");
        assert!(result.is_err());
    }

    // --- JsonSerializationWriterFactory ---

    #[test]
    fn writer_factory_content_type() {
        let factory = JsonSerializationWriterFactory;
        assert_eq!(factory.get_valid_content_type(), "application/json");
    }

    #[test]
    fn writer_factory_creates_writer() {
        let factory = JsonSerializationWriterFactory;
        let writer = factory
            .get_serialization_writer("application/json")
            .unwrap();
        let content = writer.get_serialized_content().unwrap();
        let value: serde_json::Value = serde_json::from_slice(&content).unwrap();
        assert_eq!(value, serde_json::json!({}));
    }

    // --- Roundtrip: write → serialize → parse → read ---

    #[test]
    fn roundtrip_string() {
        let factory = JsonSerializationWriterFactory;
        let mut writer = factory
            .get_serialization_writer("application/json")
            .unwrap();
        writer
            .write_string_value("greeting", &Some("hello".to_string()))
            .unwrap();
        let bytes = writer.get_serialized_content().unwrap();

        let parse_factory = JsonParseNodeFactory;
        let node = parse_factory
            .get_root_parse_node("application/json", &bytes)
            .unwrap();
        let child = node.get_child_node("greeting").unwrap();
        assert_eq!(child.get_string_value().unwrap(), "hello");
    }

    #[test]
    fn roundtrip_i32() {
        let factory = JsonSerializationWriterFactory;
        let mut writer = factory
            .get_serialization_writer("application/json")
            .unwrap();
        writer.write_i32_value("count", &Some(99)).unwrap();
        let bytes = writer.get_serialized_content().unwrap();

        let parse_factory = JsonParseNodeFactory;
        let node = parse_factory
            .get_root_parse_node("application/json", &bytes)
            .unwrap();
        let child = node.get_child_node("count").unwrap();
        assert_eq!(child.get_i32_value().unwrap(), 99);
    }

    #[test]
    fn roundtrip_bool() {
        let factory = JsonSerializationWriterFactory;
        let mut writer = factory
            .get_serialization_writer("application/json")
            .unwrap();
        writer.write_bool_value("flag", &Some(true)).unwrap();
        let bytes = writer.get_serialized_content().unwrap();

        let parse_factory = JsonParseNodeFactory;
        let node = parse_factory
            .get_root_parse_node("application/json", &bytes)
            .unwrap();
        let child = node.get_child_node("flag").unwrap();
        assert_eq!(child.get_bool_value().unwrap(), true);
    }

    #[test]
    fn roundtrip_uuid() {
        let id = uuid::Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let factory = JsonSerializationWriterFactory;
        let mut writer = factory
            .get_serialization_writer("application/json")
            .unwrap();
        writer.write_uuid_value("id", &Some(id)).unwrap();
        let bytes = writer.get_serialized_content().unwrap();

        let parse_factory = JsonParseNodeFactory;
        let node = parse_factory
            .get_root_parse_node("application/json", &bytes)
            .unwrap();
        let child = node.get_child_node("id").unwrap();
        assert_eq!(child.get_uuid_value().unwrap(), id);
    }

    #[test]
    fn roundtrip_datetime() {
        let dt = chrono::DateTime::parse_from_rfc3339("2024-06-15T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let factory = JsonSerializationWriterFactory;
        let mut writer = factory
            .get_serialization_writer("application/json")
            .unwrap();
        writer.write_date_time_value("ts", &Some(dt)).unwrap();
        let bytes = writer.get_serialized_content().unwrap();

        let parse_factory = JsonParseNodeFactory;
        let node = parse_factory
            .get_root_parse_node("application/json", &bytes)
            .unwrap();
        let child = node.get_child_node("ts").unwrap();
        let parsed = child.get_date_time_value().unwrap();
        assert_eq!(parsed, dt);
    }

    // --- Integration with registry ---

    #[test]
    fn parse_factory_registers_in_registry() {
        let mut registry = kiota_abstractions::ParseNodeFactoryRegistry::new();
        registry.register(Box::new(JsonParseNodeFactory));
        let node = registry
            .get_root_parse_node("application/json", b"true")
            .unwrap();
        assert_eq!(node.get_bool_value().unwrap(), true);
    }

    #[test]
    fn writer_factory_registers_in_registry() {
        let mut registry = kiota_abstractions::SerializationWriterFactoryRegistry::new();
        registry.register(Box::new(JsonSerializationWriterFactory));
        let writer = registry
            .get_serialization_writer("application/json")
            .unwrap();
        let content = writer.get_serialized_content().unwrap();
        assert!(!content.is_empty());
    }
}
