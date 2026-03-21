use std::collections::HashMap;

/// Represents a collection of request headers.
#[derive(Debug, Clone, Default)]
pub struct RequestHeaders {
    headers: HashMap<String, Vec<String>>,
}

impl RequestHeaders {
    pub fn new() -> Self {
        Self {
            headers: HashMap::new(),
        }
    }

    /// Adds a header value. If the header already exists, appends the value.
    pub fn add(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.headers
            .entry(key.into())
            .or_default()
            .push(value.into());
    }

    /// Sets a header value, replacing any existing values.
    pub fn put(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.headers.insert(key.into(), vec![value.into()]);
    }

    /// Gets all values for a header.
    pub fn get(&self, key: &str) -> Option<&Vec<String>> {
        self.headers.get(key)
    }

    /// Removes a header.
    pub fn remove(&mut self, key: &str) -> Option<Vec<String>> {
        self.headers.remove(key)
    }

    /// Returns true if the header exists.
    pub fn contains_key(&self, key: &str) -> bool {
        self.headers.contains_key(key)
    }

    /// Returns an iterator over all headers.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Vec<String>)> {
        self.headers.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_empty_headers() {
        let h = RequestHeaders::new();
        assert!(!h.contains_key("anything"));
    }

    #[test]
    fn default_creates_empty_headers() {
        let h = RequestHeaders::default();
        assert!(!h.contains_key("anything"));
    }

    #[test]
    fn add_single_value() {
        let mut h = RequestHeaders::new();
        h.add("Content-Type", "application/json");
        assert_eq!(
            h.get("Content-Type").unwrap(),
            &vec!["application/json".to_string()]
        );
    }

    #[test]
    fn add_appends_multiple_values() {
        let mut h = RequestHeaders::new();
        h.add("Accept", "application/json");
        h.add("Accept", "text/plain");
        let values = h.get("Accept").unwrap();
        assert_eq!(values.len(), 2);
        assert_eq!(values[0], "application/json");
        assert_eq!(values[1], "text/plain");
    }

    #[test]
    fn put_replaces_existing_values() {
        let mut h = RequestHeaders::new();
        h.add("Accept", "text/html");
        h.add("Accept", "text/plain");
        h.put("Accept", "application/json");
        let values = h.get("Accept").unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0], "application/json");
    }

    #[test]
    fn remove_returns_values() {
        let mut h = RequestHeaders::new();
        h.add("X-Custom", "val1");
        h.add("X-Custom", "val2");
        let removed = h.remove("X-Custom").unwrap();
        assert_eq!(removed.len(), 2);
        assert!(!h.contains_key("X-Custom"));
    }

    #[test]
    fn remove_missing_key_returns_none() {
        let mut h = RequestHeaders::new();
        assert!(h.remove("X-Missing").is_none());
    }

    #[test]
    fn contains_key_works() {
        let mut h = RequestHeaders::new();
        h.add("Authorization", "Bearer token");
        assert!(h.contains_key("Authorization"));
        assert!(!h.contains_key("X-Missing"));
    }

    #[test]
    fn get_missing_key_returns_none() {
        let h = RequestHeaders::new();
        assert!(h.get("X-Missing").is_none());
    }

    #[test]
    fn iter_yields_all_headers() {
        let mut h = RequestHeaders::new();
        h.add("A", "1");
        h.add("B", "2");
        let mut keys: Vec<&String> = h.iter().map(|(k, _)| k).collect();
        keys.sort();
        assert_eq!(keys, vec!["A", "B"]);
    }

    #[test]
    fn clone_is_independent() {
        let mut h = RequestHeaders::new();
        h.add("X-Key", "value");
        let mut h2 = h.clone();
        h2.put("X-Key", "other");
        assert_eq!(h.get("X-Key").unwrap()[0], "value");
        assert_eq!(h2.get("X-Key").unwrap()[0], "other");
    }
}
