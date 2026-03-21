/// HTTP methods used by request builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
    OPTIONS,
    HEAD,
    CONNECT,
    TRACE,
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::GET => write!(f, "GET"),
            Method::POST => write!(f, "POST"),
            Method::PUT => write!(f, "PUT"),
            Method::PATCH => write!(f, "PATCH"),
            Method::DELETE => write!(f, "DELETE"),
            Method::OPTIONS => write!(f, "OPTIONS"),
            Method::HEAD => write!(f, "HEAD"),
            Method::CONNECT => write!(f, "CONNECT"),
            Method::TRACE => write!(f, "TRACE"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_all_methods() {
        assert_eq!(Method::GET.to_string(), "GET");
        assert_eq!(Method::POST.to_string(), "POST");
        assert_eq!(Method::PUT.to_string(), "PUT");
        assert_eq!(Method::PATCH.to_string(), "PATCH");
        assert_eq!(Method::DELETE.to_string(), "DELETE");
        assert_eq!(Method::OPTIONS.to_string(), "OPTIONS");
        assert_eq!(Method::HEAD.to_string(), "HEAD");
        assert_eq!(Method::CONNECT.to_string(), "CONNECT");
        assert_eq!(Method::TRACE.to_string(), "TRACE");
    }

    #[test]
    fn equality() {
        assert_eq!(Method::GET, Method::GET);
        assert_ne!(Method::GET, Method::POST);
    }

    #[test]
    fn clone_preserves_value() {
        let m = Method::PATCH;
        let m2 = m;
        assert_eq!(m, m2);
    }

    #[test]
    fn hash_is_consistent() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(Method::GET);
        set.insert(Method::POST);
        set.insert(Method::GET); // duplicate
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn debug_output() {
        assert_eq!(format!("{:?}", Method::DELETE), "DELETE");
    }
}
