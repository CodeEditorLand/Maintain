//! # Test::TestImpact::Support::Manifest: Maintain Cargo manifest fixture with one declared Validate integration test target.

/// Maintain Cargo manifest fixture with one declared Validate integration test
/// target.
pub(crate) const Const: &str = "[package]\nname = \"Maintain\"\nversion = \"0.0.0\"\n\n[[test]]\nname = \"Validate\"\npath = \"Test/Validate.rs\"\n";
