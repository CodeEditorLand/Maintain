//! # Provenance::Digest::Test::SectionBytesRoundTripRestoresDerivedKindAndRejectsInvalidBytes: section bytes round-trip restores a derived kind and rejects invalid bytes

#[test]
fn Fn() {
	let Temp = Temp("restore");

	let Root = &Temp.Root;

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Rows = vec![
		Row("Authority", "Fixture", vec!["alpha", "beta"], 7),
		Row("Second", "Other", Vec::new(), 0),
	];

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&Rows,
	)
	.expect("seed state authority rows");

	let At = "Target/Knowledge.redb#DerivedStateAuthority";

	let Bytes = Section_Bytes(Root, At, None)
		.expect("section selector")
		.expect("section bytes");

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Output = Hosted::Stage::Cache::Output {
		At: At.to_string(),

		Digest: Digest.clone(),
	};

	assert_eq!(
		Read_Stage_Section(Root, &Output).as_deref(),
		Some(Bytes.as_slice())
	);

	// Clearing the kind changes the section; restore brings back the exact
	// canonical bytes and typed rows.
	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&[],
	)
	.expect("clear state authority rows");

	assert_ne!(
		Section_Bytes(Root, At, None)
			.expect("cleared selector")
			.expect("cleared bytes"),
		Bytes
	);

	assert!(Restore_Stage_Section(Root, &Output, &Bytes));

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		)
		.expect("restored rows"),
		Rows
	);

	assert_eq!(
		Read_Stage_Section(Root, &Output).as_deref(),
		Some(Bytes.as_slice())
	);

	// A digest mismatch never touches the store.
	let Mutated =
		b"StateAuthority\tAuthority\tprovenance\t\tAuthority=Tampered\n"
			.to_vec();

	assert!(!Restore_Stage_Section(Root, &Output, &Mutated));

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		)
		.expect("rows unchanged"),
		Rows
	);

	// Bytes that hash to their own digest but fail the typed decode or
	// re-encode round-trip are refused and leave the store unchanged.
	let Invalid =
		b"StateAuthority\tAuthority\tprovenance\t\tUndeclared=Value\n"
			.to_vec();

	let Invalid_Output = Hosted::Stage::Cache::Output {
		At: At.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(&Invalid),
	};

	assert!(!Restore_Stage_Section(Root, &Invalid_Output, &Invalid));

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		)
		.expect("rows still unchanged"),
		Rows
	);

	// Non-derived selectors and unknown kinds have no typed restore hook.
	let Family = Hosted::Stage::Cache::Output {
		At: String::from("Target/Knowledge.redb#Contract.Command"),

		Digest: Digest.clone(),
	};

	assert!(!Restore_Stage_Section(Root, &Family, &Bytes));

	let Unknown = Hosted::Stage::Cache::Output {
		At: String::from("Target/Knowledge.redb#DerivedNoSuchKind"),

		Digest: Digest.clone(),
	};

	assert!(!Restore_Stage_Section(Root, &Unknown, &Bytes));

	let File_Section = Hosted::Stage::Cache::Output {
		At: String::from("Element/Other.ts#Section"),

		Digest: Digest.clone(),
	};

	assert!(Read_Stage_Section(Root, &File_Section).is_none());

	// A fresh worktree root without a store is created and published on
	// restore, then re-read to the same section digest.
	let Fresh = Temp("fresh");

	assert!(Restore_Stage_Section(&Fresh.Root, &Output, &Bytes));

	assert_eq!(
		Section_Bytes(&Fresh.Root, At, None)
			.expect("fresh selector")
			.expect("fresh bytes"),
		Bytes
	);
}

use super::{Row::Fn as Row, Temp::Fn as Temp};

use crate::Provenance::Digest::Section::{Bytes::Fn as Section_Bytes, Read_Stage::Fn as Read_Stage_Section, Restore_Stage::Fn as Restore_Stage_Section};
