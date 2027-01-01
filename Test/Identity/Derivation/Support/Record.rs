//! # Test::Identity::Derivation::Support::Record: A record built from scratch, so a test can move one field at a time.

/// A record built from scratch, so a test can move one field at a time.
pub(crate) fn Fn() -> Identity::IdentityIdentity {
	Identity::IdentityIdentity {
		Composition: crate::Support::Complete::Fn("composition"),

		Configuration: crate::Support::Complete::Fn("configuration"),

		Dependency: crate::Support::Complete::Fn("dependency"),

		Product: "Maintain".to_string(),

		Revision: crate::Support::Complete::Fn("revision"),

		Schema: Schema::IdentitySchema::Current,

		Version: "0.0.1".to_string(),
	}
}

use Identity::Schema;
