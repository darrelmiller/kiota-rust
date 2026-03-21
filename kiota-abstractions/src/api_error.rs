use thiserror::Error;

/// Base error type for API errors returned by Kiota-generated clients.
#[derive(Error, Debug)]
pub struct ApiError {
    /// The HTTP status code of the response.
    pub status_code: Option<i32>,
    /// The error message.
    pub message: String,
    /// The response headers.
    pub response_headers: std::collections::HashMap<String, Vec<String>>,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "API Error (status {}): {}",
            self.status_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
            self.message
        )
    }
}

impl Default for ApiError {
    fn default() -> Self {
        Self {
            status_code: None,
            message: String::new(),
            response_headers: std::collections::HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_has_no_status_code() {
        let err = ApiError::default();
        assert!(err.status_code.is_none());
        assert!(err.message.is_empty());
        assert!(err.response_headers.is_empty());
    }

    #[test]
    fn display_with_status_code() {
        let err = ApiError {
            status_code: Some(404),
            message: "Not Found".to_string(),
            response_headers: std::collections::HashMap::new(),
        };
        assert_eq!(format!("{err}"), "API Error (status 404): Not Found");
    }

    #[test]
    fn display_without_status_code() {
        let err = ApiError {
            status_code: None,
            message: "Something went wrong".to_string(),
            response_headers: std::collections::HashMap::new(),
        };
        assert_eq!(
            format!("{err}"),
            "API Error (status unknown): Something went wrong"
        );
    }

    #[test]
    fn is_std_error() {
        let err = ApiError {
            status_code: Some(500),
            message: "Internal Server Error".to_string(),
            response_headers: std::collections::HashMap::new(),
        };
        let _: &dyn std::error::Error = &err;
    }

    #[test]
    fn response_headers_are_preserved() {
        let mut headers = std::collections::HashMap::new();
        headers.insert(
            "x-request-id".to_string(),
            vec!["abc-123".to_string()],
        );
        let err = ApiError {
            status_code: Some(429),
            message: "Rate limited".to_string(),
            response_headers: headers,
        };
        assert_eq!(
            err.response_headers.get("x-request-id").unwrap(),
            &vec!["abc-123".to_string()]
        );
    }
}
