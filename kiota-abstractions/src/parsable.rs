use std::collections::HashMap;

/// Trait that model classes implement to support serialization and deserialization.
pub trait Parsable: Send + Sync {
    /// Gets the deserialization information for this object.
    /// Returns a map of field name to setter function.
    fn get_field_deserializers(
        &self,
    ) -> HashMap<String, Box<dyn Fn(&dyn crate::ParseNode) -> Box<dyn std::any::Any>>>;

    /// Serializes this object to the given writer.
    fn serialize(
        &self,
        writer: &mut dyn crate::SerializationWriter,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

/// Trait for model classes that hold additional properties not defined in the schema.
pub trait AdditionalDataHolder {
    /// Gets the additional data.
    fn additional_data(&self) -> &HashMap<String, serde_json::Value>;
    /// Gets a mutable reference to the additional data.
    fn additional_data_mut(&mut self) -> &mut HashMap<String, serde_json::Value>;
}

/// Marker trait for types that can serve as request options.
pub trait RequestOption: Send + Sync + std::fmt::Debug {}

/// Type alias for parsable factory functions used in error mappings.
pub type ParsableFactory =
    Box<dyn Fn(&dyn crate::ParseNode) -> Box<dyn std::error::Error + Send + Sync> + Send + Sync>;
