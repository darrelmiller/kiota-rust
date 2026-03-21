//! # Kiota Abstractions for Rust
//!
//! Core traits and types for Kiota-generated API clients.
//! Generated code depends on these abstractions at compile time.

mod api_error;
mod authentication;
mod headers;
mod method;
mod parsable;
mod parse_node;
mod request_adapter;
mod request_information;
mod serialization_writer;

pub use api_error::*;
pub use authentication::*;
pub use headers::*;
pub use method::*;
pub use parsable::*;
pub use parse_node::*;
pub use request_adapter::*;
pub use request_information::*;
pub use serialization_writer::*;

/// Re-export commonly used types from dependencies
pub use chrono;
pub use serde_json;
pub use uuid;
pub use serde::{Serialize, Deserialize};

/// Generic request configuration with query parameters.
#[derive(Debug, Default)]
pub struct RequestConfiguration<T: Default> {
    /// Request headers
    pub headers: RequestHeaders,
    /// Query parameters
    pub query_parameters: T,
    /// Request options
    pub options: Vec<Box<dyn RequestOption>>,
}

/// Default query parameters (empty) for requests without specific query params.
#[derive(Debug, Clone, Default)]
pub struct DefaultQueryParameters;
