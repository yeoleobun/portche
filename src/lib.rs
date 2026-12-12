#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

/// The published package name.
pub const CRATE_NAME: &str = "portche";

/// The published package version.
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_identity_is_available() {
        assert_eq!(CRATE_NAME, "portche");
        assert!(!CRATE_VERSION.is_empty());
    }
}
