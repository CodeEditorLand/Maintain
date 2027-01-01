//! # Test::GenerationEffect::Cases::Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not: A dry-run `Record` returns the receipt without opening the store; a real `Record` writes one `Receipt` row; a record without a store is refused.

#[test]
fn Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not() {

	let Scratch = Scratch::New("record");

	let Store = Scratch.Store();

	let Effect = Effect::GenerationEffect::Record {
		Receipt:String::from("Element/Out.ts:unchanged"),

		Produced_By:String::from("Test"),
	};

	assert_eq!(
		Emit::Apply::Fn(&Effect, true, Some(&Store))
			.expect("dry record")
			.Receipt
			.as_deref(),

		Some("Element/Out.ts:unchanged")
	);

	assert!(!Store.exists(), "a dry run must not open the receipt store");

	let Refused = Emit::Apply::Fn(&Effect, false, None)
		.expect_err("a real record needs a store");

	assert!(
		Refused.to_string().contains("needs a store"),

		"the refusal names the missing store: {Refused}"
	);

	assert_eq!(
		Emit::Apply::Fn(&Effect, false, Some(&Store))
			.expect("record")
			.Receipt
			.as_deref(),

		Some("Element/Out.ts:unchanged")
	);

	let Rows = Receipt::Read(&Store).expect("receipts");

	assert_eq!(Rows.len(), 1, "one receipt row is written");

	assert_eq!(Rows[0].Element, "Test");

	assert_eq!(Rows[0].ID, "Element/Out.ts:unchanged");

	assert_eq!(Rows[0].Rule, "generation:record");

	assert_eq!(Rows[0].Verdict, "recorded");
}

use ::Generator::Codegen::Engine::Emit;

use Store::{Build::Generation::Effect, Workflow::Receipt};

use crate::Support::Scratch::SupportScratch as Scratch;
