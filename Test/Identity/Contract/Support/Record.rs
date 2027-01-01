//! # Test::Identity::Contract::Support::Record: A schema-2 record, so a test can seal one record under two profiles.

/// A schema-2 record, so a test can seal one record under two profiles.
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
