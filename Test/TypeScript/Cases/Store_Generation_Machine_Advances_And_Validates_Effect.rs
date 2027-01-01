//! # Test::TypeScript::Cases::Store_Generation_Machine_Advances_And_Validates_Effect: The authored `Generation` rows advance through `Store::Build::Generation::Advance` and the pure `Effect::Enum` validates a write.

#[test]
fn Store_Generation_Machine_Advances_And_Validates_Effect() {
	assert_eq!(Advance::Fn("Discovered", "Plan").expect("plan"), "Planned");

	assert_eq!(Advance::Fn("Compared", "Skip").expect("skip"), "Unchanged");

	let Write = Effect::GenerationEffect::Write {
		Path: "Element/Out.ts".to_string(),

		Bytes: b"x".to_vec(),

		Producer: "Test".to_string(),
	};

	assert!(Write.Validate().is_ok());

	assert_eq!(Write.Text(), "Write");

	assert_eq!(Write.Path(), Some("Element/Out.ts"));

	use Store::Build::Generation::{Advance, Effect};
}
