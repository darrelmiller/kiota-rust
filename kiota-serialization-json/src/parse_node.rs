use kiota_abstractions::ParseNode;
use serde_json::Value;

/// JSON implementation of the ParseNode trait.
pub struct JsonParseNode {
    value: Value,
}

impl JsonParseNode {
    pub fn new(value: Value) -> Self {
        Self { value }
    }
}

impl ParseNode for JsonParseNode {
    fn get_string_value(&self) -> Option<String> {
        self.value.as_str().map(|s| s.to_string())
    }

    fn get_bool_value(&self) -> Option<bool> {
        self.value.as_bool()
    }

    fn get_i32_value(&self) -> Option<i32> {
        self.value.as_i64().and_then(|v| i32::try_from(v).ok())
    }

    fn get_i64_value(&self) -> Option<i64> {
        self.value.as_i64()
    }

    fn get_f32_value(&self) -> Option<f32> {
        self.value.as_f64().map(|v| v as f32)
    }

    fn get_f64_value(&self) -> Option<f64> {
        self.value.as_f64()
    }

    fn get_uuid_value(&self) -> Option<uuid::Uuid> {
        self.value
            .as_str()
            .and_then(|s| uuid::Uuid::parse_str(s).ok())
    }

    fn get_date_time_value(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.value
            .as_str()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc))
    }

    fn get_date_value(&self) -> Option<chrono::NaiveDate> {
        self.value
            .as_str()
            .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
    }

    fn get_time_value(&self) -> Option<chrono::NaiveTime> {
        self.value
            .as_str()
            .and_then(|s| chrono::NaiveTime::parse_from_str(s, "%H:%M:%S").ok())
    }

    fn get_duration_value(&self) -> Option<chrono::Duration> {
        self.value.as_str().and_then(|s| {
            if let Some(secs) = s.strip_prefix("PT").and_then(|s| s.strip_suffix('S')) {
                secs.parse::<i64>().ok().map(chrono::Duration::seconds)
            } else {
                None
            }
        })
    }

    fn get_byte_array_value(&self) -> Option<Vec<u8>> {
        self.value
            .as_str()
            .map(|s| s.as_bytes().to_vec())
    }

    fn get_raw_value(&self) -> Option<serde_json::Value> {
        if self.value.is_null() {
            None
        } else {
            Some(self.value.clone())
        }
    }

    fn get_child_node(&self, identifier: &str) -> Option<Box<dyn ParseNode>> {
        self.value
            .get(identifier)
            .map(|v| Box::new(JsonParseNode::new(v.clone())) as Box<dyn ParseNode>)
    }

    fn get_collection_of_nodes(&self) -> Vec<Box<dyn ParseNode>> {
        match &self.value {
            Value::Array(arr) => arr
                .iter()
                .map(|item| Box::new(JsonParseNode::new(item.clone())) as Box<dyn ParseNode>)
                .collect(),
            _ => Vec::new(),
        }
    }

    fn get_collection_of_primitive_string_values(&self) -> Vec<String> {
        match &self.value {
            Value::Array(arr) => arr
                .iter()
                .filter_map(|item| item.as_str().map(|s| s.to_string()))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn get_collection_of_primitive_i32_values(&self) -> Vec<i32> {
        match &self.value {
            Value::Array(arr) => arr
                .iter()
                .filter_map(|item| item.as_i64().and_then(|v| i32::try_from(v).ok()))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn get_collection_of_primitive_i64_values(&self) -> Vec<i64> {
        match &self.value {
            Value::Array(arr) => arr.iter().filter_map(|item| item.as_i64()).collect(),
            _ => Vec::new(),
        }
    }

    fn get_collection_of_primitive_f64_values(&self) -> Vec<f64> {
        match &self.value {
            Value::Array(arr) => arr.iter().filter_map(|item| item.as_f64()).collect(),
            _ => Vec::new(),
        }
    }

    fn get_collection_of_primitive_bool_values(&self) -> Vec<bool> {
        match &self.value {
            Value::Array(arr) => arr.iter().filter_map(|item| item.as_bool()).collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // --- Primitive getters ---

    #[test]
    fn get_string_value_from_string() {
        let node = JsonParseNode::new(json!("hello"));
        assert_eq!(node.get_string_value().unwrap(), "hello");
    }

    #[test]
    fn get_string_value_from_number_is_none() {
        let node = JsonParseNode::new(json!(42));
        assert!(node.get_string_value().is_none());
    }

    #[test]
    fn get_string_value_from_null_is_none() {
        let node = JsonParseNode::new(json!(null));
        assert!(node.get_string_value().is_none());
    }

    #[test]
    fn get_bool_value_true() {
        let node = JsonParseNode::new(json!(true));
        assert_eq!(node.get_bool_value().unwrap(), true);
    }

    #[test]
    fn get_bool_value_false() {
        let node = JsonParseNode::new(json!(false));
        assert_eq!(node.get_bool_value().unwrap(), false);
    }

    #[test]
    fn get_bool_value_from_string_is_none() {
        let node = JsonParseNode::new(json!("true"));
        assert!(node.get_bool_value().is_none());
    }

    #[test]
    fn get_i32_value() {
        let node = JsonParseNode::new(json!(42));
        assert_eq!(node.get_i32_value().unwrap(), 42);
    }

    #[test]
    fn get_i32_value_negative() {
        let node = JsonParseNode::new(json!(-100));
        assert_eq!(node.get_i32_value().unwrap(), -100);
    }

    #[test]
    fn get_i32_value_overflow_returns_none() {
        let node = JsonParseNode::new(json!(3_000_000_000i64));
        assert!(node.get_i32_value().is_none());
    }

    #[test]
    fn get_i64_value() {
        let node = JsonParseNode::new(json!(9_999_999_999i64));
        assert_eq!(node.get_i64_value().unwrap(), 9_999_999_999);
    }

    #[test]
    fn get_f32_value() {
        let node = JsonParseNode::new(json!(3.14));
        let v = node.get_f32_value().unwrap();
        assert!((v - 3.14f32).abs() < 0.001);
    }

    #[test]
    fn get_f64_value() {
        let node = JsonParseNode::new(json!(3.141592653589793));
        let v = node.get_f64_value().unwrap();
        assert!((v - std::f64::consts::PI).abs() < 1e-10);
    }

    #[test]
    fn get_f64_value_from_string_is_none() {
        let node = JsonParseNode::new(json!("3.14"));
        assert!(node.get_f64_value().is_none());
    }

    // --- Special types ---

    #[test]
    fn get_uuid_value() {
        let id = "550e8400-e29b-41d4-a716-446655440000";
        let node = JsonParseNode::new(json!(id));
        let uuid = node.get_uuid_value().unwrap();
        assert_eq!(uuid.to_string(), id);
    }

    #[test]
    fn get_uuid_value_invalid_returns_none() {
        let node = JsonParseNode::new(json!("not-a-uuid"));
        assert!(node.get_uuid_value().is_none());
    }

    #[test]
    fn get_uuid_value_from_number_is_none() {
        let node = JsonParseNode::new(json!(12345));
        assert!(node.get_uuid_value().is_none());
    }

    #[test]
    fn get_date_time_value() {
        let node = JsonParseNode::new(json!("2024-01-15T10:30:00Z"));
        let dt = node.get_date_time_value().unwrap();
        assert_eq!(dt.year(), 2024);
        assert_eq!(dt.month(), 1);
        assert_eq!(dt.day(), 15);
        assert_eq!(dt.hour(), 10);
        assert_eq!(dt.minute(), 30);
    }

    #[test]
    fn get_date_time_value_with_offset() {
        let node = JsonParseNode::new(json!("2024-06-15T10:30:00+05:00"));
        let dt = node.get_date_time_value().unwrap();
        // Should be converted to UTC: 10:30 +05:00 = 05:30 UTC
        assert_eq!(dt.hour(), 5);
        assert_eq!(dt.minute(), 30);
    }

    #[test]
    fn get_date_time_value_invalid_returns_none() {
        let node = JsonParseNode::new(json!("not-a-date"));
        assert!(node.get_date_time_value().is_none());
    }

    #[test]
    fn get_date_value() {
        let node = JsonParseNode::new(json!("2024-01-15"));
        let d = node.get_date_value().unwrap();
        assert_eq!(d.year(), 2024);
        assert_eq!(d.month(), 1);
        assert_eq!(d.day(), 15);
    }

    #[test]
    fn get_date_value_invalid_returns_none() {
        let node = JsonParseNode::new(json!("15/01/2024"));
        assert!(node.get_date_value().is_none());
    }

    #[test]
    fn get_time_value() {
        let node = JsonParseNode::new(json!("14:30:45"));
        let t = node.get_time_value().unwrap();
        assert_eq!(t.hour(), 14);
        assert_eq!(t.minute(), 30);
        assert_eq!(t.second(), 45);
    }

    #[test]
    fn get_time_value_invalid_returns_none() {
        let node = JsonParseNode::new(json!("2:30 PM"));
        assert!(node.get_time_value().is_none());
    }

    #[test]
    fn get_duration_value() {
        let node = JsonParseNode::new(json!("PT3600S"));
        let d = node.get_duration_value().unwrap();
        assert_eq!(d.num_seconds(), 3600);
    }

    #[test]
    fn get_duration_value_invalid_returns_none() {
        let node = JsonParseNode::new(json!("1 hour"));
        assert!(node.get_duration_value().is_none());
    }

    #[test]
    fn get_duration_value_without_prefix_returns_none() {
        let node = JsonParseNode::new(json!("3600S"));
        assert!(node.get_duration_value().is_none());
    }

    // --- Binary ---

    #[test]
    fn get_byte_array_value() {
        let node = JsonParseNode::new(json!("hello"));
        let bytes = node.get_byte_array_value().unwrap();
        assert_eq!(bytes, b"hello");
    }

    #[test]
    fn get_byte_array_value_from_number_is_none() {
        let node = JsonParseNode::new(json!(42));
        assert!(node.get_byte_array_value().is_none());
    }

    // --- Child nodes ---

    #[test]
    fn get_child_node_existing() {
        let node = JsonParseNode::new(json!({"name": "Alice", "age": 30}));
        let child = node.get_child_node("name").unwrap();
        assert_eq!(child.get_string_value().unwrap(), "Alice");
    }

    #[test]
    fn get_child_node_nested_object() {
        let node = JsonParseNode::new(json!({"address": {"city": "Seattle"}}));
        let address = node.get_child_node("address").unwrap();
        let city = address.get_child_node("city").unwrap();
        assert_eq!(city.get_string_value().unwrap(), "Seattle");
    }

    #[test]
    fn get_child_node_missing_returns_none() {
        let node = JsonParseNode::new(json!({"name": "Alice"}));
        assert!(node.get_child_node("age").is_none());
    }

    // --- Collections ---

    #[test]
    fn get_collection_of_nodes() {
        let node = JsonParseNode::new(json!([{"id": 1}, {"id": 2}, {"id": 3}]));
        let nodes = node.get_collection_of_nodes();
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[0].get_child_node("id").unwrap().get_i32_value().unwrap(), 1);
        assert_eq!(nodes[2].get_child_node("id").unwrap().get_i32_value().unwrap(), 3);
    }

    #[test]
    fn get_collection_of_nodes_from_non_array_is_empty() {
        let node = JsonParseNode::new(json!({"not": "array"}));
        assert!(node.get_collection_of_nodes().is_empty());
    }

    #[test]
    fn get_collection_of_primitive_string_values() {
        let node = JsonParseNode::new(json!(["a", "b", "c"]));
        let values = node.get_collection_of_primitive_string_values();
        assert_eq!(values, vec!["a", "b", "c"]);
    }

    #[test]
    fn get_collection_of_primitive_string_values_skips_non_strings() {
        let node = JsonParseNode::new(json!(["a", 42, "c"]));
        let values = node.get_collection_of_primitive_string_values();
        assert_eq!(values, vec!["a", "c"]);
    }

    #[test]
    fn get_collection_of_primitive_i32_values() {
        let node = JsonParseNode::new(json!([1, 2, 3]));
        let values = node.get_collection_of_primitive_i32_values();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn get_collection_of_primitive_i64_values() {
        let node = JsonParseNode::new(json!([100, 200, 9999999999i64]));
        let values = node.get_collection_of_primitive_i64_values();
        assert_eq!(values, vec![100, 200, 9999999999i64]);
    }

    #[test]
    fn get_collection_of_primitive_f64_values() {
        let node = JsonParseNode::new(json!([1.1, 2.2, 3.3]));
        let values = node.get_collection_of_primitive_f64_values();
        assert_eq!(values.len(), 3);
        assert!((values[0] - 1.1).abs() < 0.001);
    }

    #[test]
    fn get_collection_of_primitive_bool_values() {
        let node = JsonParseNode::new(json!([true, false, true]));
        let values = node.get_collection_of_primitive_bool_values();
        assert_eq!(values, vec![true, false, true]);
    }

    #[test]
    fn collection_from_non_array_is_empty() {
        let node = JsonParseNode::new(json!("not an array"));
        assert!(node.get_collection_of_primitive_string_values().is_empty());
        assert!(node.get_collection_of_primitive_i32_values().is_empty());
        assert!(node.get_collection_of_primitive_i64_values().is_empty());
        assert!(node.get_collection_of_primitive_f64_values().is_empty());
        assert!(node.get_collection_of_primitive_bool_values().is_empty());
    }

    // --- Use via trait object ---

    #[test]
    fn usable_as_dyn_parse_node() {
        let node: Box<dyn ParseNode> = Box::new(JsonParseNode::new(json!("test")));
        assert_eq!(node.get_string_value().unwrap(), "test");
    }

    // --- chrono imports needed for assertions ---
    use chrono::Datelike;
    use chrono::Timelike;
}
