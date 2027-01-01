//! # Test::Identity::Derivation::Cases::EveryFieldMovesTheKey: Assert moving each of the seven fields changes the fingerprint.

/// Assert moving each of the seven fields changes the fingerprint.
#[test]
fn EveryFieldMovesTheKey() {
	let Base = Record();

	let Key = Fingerprint::Fn(&Base);

	let Mutations: [(&str, Identity::IdentityIdentity); 7] = [
		(
			"Schema",
			Identity::IdentityIdentity {
				Schema: Schema::IdentitySchema::Fn(1)
					.expect("schema 1 is defined"),
				..Base.clone()
			},
		),
		(
			"Product",
			Identity::IdentityIdentity {
				Product: "FIDDEE".to_string(),
				..Base.clone()
			},
		),
		(
			"Version",
			Identity::IdentityIdentity {
				Version: "0.0.2".to_string(),
				..Base.clone()
			},
		),
		(
			"Revision",
			Identity::IdentityIdentity {
				Revision: Complete("revision-moved"),
				..Base.clone()
			},
		),
		(
			"Dependency",
			Identity::IdentityIdentity {
				Dependency: Complete("dependency-moved"),
				..Base.clone()
			},
		),
		(
			"Composition",
			Identity::IdentityIdentity {
				Composition: Complete("composition-moved"),
				..Base.clone()
			},
		),
		(
			"Configuration",
			Identity::IdentityIdentity {
				Configuration: Complete("configuration-moved"),
				..Base.clone()
			},
		),
	];

	for (Field, Each) in Mutations {
		assert_ne!(Fingerprint::Fn(&Each), Key, "{} is in the key", Field);
	}
}

use Identity::{Fingerprint, Schema};

use crate::Support::{Complete::Fn as Complete, Record::Fn as Record};
