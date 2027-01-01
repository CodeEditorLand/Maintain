//! # Test::Identity::Contract::Cases::SchemaRejectsWhatIsNotASchema: Assert schema 1 and 2 are accepted, 0 and 3 are refused by `Fn` and serde, and 2 is `Current`.

/// Assert schema 1 and 2 are accepted, 0 and 3 are refused by `Fn` and serde,
/// and 2 is `Current`.
#[test]
fn SchemaRejectsWhatIsNotASchema() {
	assert!(Schema::IdentitySchema::Fn(0).is_none());

	assert!(Schema::IdentitySchema::Fn(3).is_none());

	assert!(Schema::IdentitySchema::Fn(1).is_some());

	assert!(Schema::IdentitySchema::Fn(2).is_some());

	assert!(serde_json::from_str::<Schema::IdentitySchema>("0").is_err());

	assert!(serde_json::from_str::<Schema::IdentitySchema>("3").is_err());

	assert_eq!(
		serde_json::from_str::<Schema::IdentitySchema>("2")
			.expect("schema 2 is defined"),
		Schema::IdentitySchema::Current
	);
}

use Identity::Schema;
