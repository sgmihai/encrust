pub const PROTOCOL_VERSION: &str = "1.0";
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns true if the given version string is compatible with the current protocol.
pub fn is_compatible(version: &str) -> bool {
    // For v1, only exact match is supported
    version == PROTOCOL_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_version() {
        assert_eq!(PROTOCOL_VERSION, "1.0");
    }

    #[test]
    fn test_compatibility() {
        assert!(is_compatible("1.0"));
        assert!(!is_compatible("2.0"));
        assert!(!is_compatible("0.9"));
    }
}
