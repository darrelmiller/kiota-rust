use kiota_abstractions::SerializationWriter;
use std::collections::HashMap;

/// JSON implementation of the SerializationWriter trait.
pub struct JsonSerializationWriter {
    value: serde_json::Map<String, serde_json::Value>,
}

impl JsonSerializationWriter {
    pub fn new() -> Self {
        Self {
            value: serde_json::Map::new(),
        }
    }
}

impl Default for JsonSerializationWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl SerializationWriter for JsonSerializationWriter {
    fn write_string_value(
        &mut self,
        key: &str,
        value: &Option<String>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::Value::String(v.clone()));
        }
        Ok(())
    }

    fn write_bool_value(
        &mut self,
        key: &str,
        value: &Option<bool>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::Value::Bool(*v));
        }
        Ok(())
    }

    fn write_i32_value(
        &mut self,
        key: &str,
        value: &Option<i32>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::json!(*v));
        }
        Ok(())
    }

    fn write_i64_value(
        &mut self,
        key: &str,
        value: &Option<i64>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::json!(*v));
        }
        Ok(())
    }

    fn write_f32_value(
        &mut self,
        key: &str,
        value: &Option<f32>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::json!(*v));
        }
        Ok(())
    }

    fn write_f64_value(
        &mut self,
        key: &str,
        value: &Option<f64>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::json!(*v));
        }
        Ok(())
    }

    fn write_uuid_value(
        &mut self,
        key: &str,
        value: &Option<uuid::Uuid>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::Value::String(v.to_string()));
        }
        Ok(())
    }

    fn write_date_time_value(
        &mut self,
        key: &str,
        value: &Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            self.value
                .insert(key.to_string(), serde_json::Value::String(v.to_rfc3339()));
        }
        Ok(())
    }

    fn write_byte_array_value(
        &mut self,
        key: &str,
        value: &Option<Vec<u8>>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(v) = value {
            use std::fmt::Write;
            let mut encoded = String::new();
            for byte in v {
                write!(&mut encoded, "{byte:02x}").unwrap();
            }
            self.value
                .insert(key.to_string(), serde_json::Value::String(encoded));
        }
        Ok(())
    }

    fn start_object(&mut self, _key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // For JSON, objects are handled inline
        Ok(())
    }

    fn end_object(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    fn write_raw_value(
        &mut self,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if !value.is_null() {
            self.value.insert(key.to_string(), value.clone());
        }
        Ok(())
    }

    fn write_additional_data(
        &mut self,
        value: &HashMap<String, serde_json::Value>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        for (k, v) in value {
            self.value.insert(k.clone(), v.clone());
        }
        Ok(())
    }

    fn get_serialized_content(&self) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
        let json = serde_json::Value::Object(self.value.clone());
        Ok(serde_json::to_vec(&json)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write_and_parse(writer: &JsonSerializationWriter) -> serde_json::Value {
        let bytes = writer.get_serialized_content().unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[test]
    fn new_produces_empty_object() {
        let writer = JsonSerializationWriter::new();
        let result = write_and_parse(&writer);
        assert_eq!(result, json!({}));
    }

    #[test]
    fn default_produces_empty_object() {
        let writer = JsonSerializationWriter::default();
        let result = write_and_parse(&writer);
        assert_eq!(result, json!({}));
    }

    #[test]
    fn write_string_value() {
        let mut writer = JsonSerializationWriter::new();
        writer
            .write_string_value("name", &Some("Alice".to_string()))
            .unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["name"], "Alice");
    }

    #[test]
    fn write_string_value_none_skips() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_string_value("name", &None).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result, json!({}));
    }

    #[test]
    fn write_bool_value_true() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_bool_value("active", &Some(true)).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["active"], true);
    }

    #[test]
    fn write_bool_value_false() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_bool_value("active", &Some(false)).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["active"], false);
    }

    #[test]
    fn write_bool_value_none_skips() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_bool_value("active", &None).unwrap();
        let result = write_and_parse(&writer);
        assert!(result.get("active").is_none());
    }

    #[test]
    fn write_i32_value() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_i32_value("count", &Some(42)).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["count"], 42);
    }

    #[test]
    fn write_i32_value_negative() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_i32_value("offset", &Some(-10)).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["offset"], -10);
    }

    #[test]
    fn write_i64_value() {
        let mut writer = JsonSerializationWriter::new();
        writer
            .write_i64_value("big", &Some(9_999_999_999i64))
            .unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["big"], 9_999_999_999i64);
    }

    #[test]
    fn write_f32_value() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_f32_value("ratio", &Some(0.5f32)).unwrap();
        let result = write_and_parse(&writer);
        let v = result["ratio"].as_f64().unwrap();
        assert!((v - 0.5).abs() < 0.01);
    }

    #[test]
    fn write_f64_value() {
        let mut writer = JsonSerializationWriter::new();
        writer
            .write_f64_value("pi", &Some(std::f64::consts::PI))
            .unwrap();
        let result = write_and_parse(&writer);
        let v = result["pi"].as_f64().unwrap();
        assert!((v - std::f64::consts::PI).abs() < 1e-10);
    }

    #[test]
    fn write_uuid_value() {
        let mut writer = JsonSerializationWriter::new();
        let id = uuid::Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
        writer.write_uuid_value("id", &Some(id)).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(
            result["id"],
            "550e8400-e29b-41d4-a716-446655440000"
        );
    }

    #[test]
    fn write_uuid_value_none_skips() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_uuid_value("id", &None).unwrap();
        let result = write_and_parse(&writer);
        assert!(result.get("id").is_none());
    }

    #[test]
    fn write_date_time_value() {
        let mut writer = JsonSerializationWriter::new();
        let dt = chrono::DateTime::parse_from_rfc3339("2024-01-15T10:30:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        writer.write_date_time_value("created", &Some(dt)).unwrap();
        let result = write_and_parse(&writer);
        let s = result["created"].as_str().unwrap();
        assert!(s.contains("2024-01-15"));
        assert!(s.contains("10:30:00"));
    }

    #[test]
    fn write_byte_array_value() {
        let mut writer = JsonSerializationWriter::new();
        writer
            .write_byte_array_value("data", &Some(vec![0xDE, 0xAD, 0xBE, 0xEF]))
            .unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["data"], "deadbeef");
    }

    #[test]
    fn write_byte_array_value_none_skips() {
        let mut writer = JsonSerializationWriter::new();
        writer.write_byte_array_value("data", &None).unwrap();
        let result = write_and_parse(&writer);
        assert!(result.get("data").is_none());
    }

    #[test]
    fn write_additional_data() {
        let mut writer = JsonSerializationWriter::new();
        let mut additional = HashMap::new();
        additional.insert("extra1".to_string(), json!("value1"));
        additional.insert("extra2".to_string(), json!(42));
        writer.write_additional_data(&additional).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["extra1"], "value1");
        assert_eq!(result["extra2"], 42);
    }

    #[test]
    fn write_multiple_fields() {
        let mut writer = JsonSerializationWriter::new();
        writer
            .write_string_value("name", &Some("Bob".to_string()))
            .unwrap();
        writer.write_i32_value("age", &Some(30)).unwrap();
        writer.write_bool_value("active", &Some(true)).unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result["name"], "Bob");
        assert_eq!(result["age"], 30);
        assert_eq!(result["active"], true);
    }

    #[test]
    fn start_and_end_object_are_no_ops() {
        let mut writer = JsonSerializationWriter::new();
        writer.start_object("obj").unwrap();
        writer.end_object().unwrap();
        let result = write_and_parse(&writer);
        assert_eq!(result, json!({}));
    }

    #[test]
    fn get_serialized_content_is_valid_json() {
        let mut writer = JsonSerializationWriter::new();
        writer
            .write_string_value("key", &Some("value".to_string()))
            .unwrap();
        let bytes = writer.get_serialized_content().unwrap();
        let s = String::from_utf8(bytes).unwrap();
        assert!(s.starts_with('{'));
        assert!(s.ends_with('}'));
        let _: serde_json::Value = serde_json::from_str(&s).unwrap();
    }
}
