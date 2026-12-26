//! # Test::Identity::Derivation::Cases::EveryFieldMovesTheKey: Assert moving each of the seven fields changes the fingerprint.

/// Assert moving each of the seven fields changes the fingerprint.
#[test]
fn Fn() {

	let Base = Record();

	let Key = Fingerprint::Fn(&Base);

	let Mutations:[(&str, Identity::Struct); 7] = [
		(
			"Schema",

			Identity::Struct {
				Schema:Schema::Type::Fn(1).expect("schema 1 is defined"),
				..Base.clone()
			},
		),

		(
			"Product",

			Identity::Struct { Product:"FIDDEE".to_string(), ..Base.clone() },
		),

		(
			"Version",

			Identity::Struct { Version:"0.0.2".to_string(), ..Base.clone() },
		),

		(
			"Revision",

			Identity::Struct {
				Revision:Complete("revision-moved"),
				..Base.clone()
			},
		),

		(
			"Dependency",

			Identity::Struct {
				Dependency:Complete("dependency-moved"),
				..Base.clone()
			},
		),

		(
			"Composition",

			Identity::Struct {
				Composition:Complete("composition-moved"),
				..Base.clone()
			},
		),

		(
			"Configuration",

			Identity::Struct {
				Configuration:Complete("configuration-moved"),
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
