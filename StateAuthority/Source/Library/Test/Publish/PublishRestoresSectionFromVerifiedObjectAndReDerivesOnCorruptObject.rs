//! # StateAuthority::Test::Publish::PublishRestoresSectionFromVerifiedObjectAndReDerivesOnCorruptObject: Publish Restores Section From Verified Object And Re Derives On Corrupt Object

#[test]
pub fn Fn() {
	let Temp = Temp("restore");

	for &Relative in Inputs {
		TestSupport::Scratch::Write::Fn(
			&Temp.Root,
			Relative,
			"// fixture input\n",
		);
	}

	let Root = &Temp.Root;

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&Store_Path, &[]).expect("create store");

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&[Row()],
	)
	.expect("seed rows");

	let Input = Hosted::Derivation::Machine::New()
		.Key_Of::<Domain>(&StateAuthorityInput::New(Root))
		.expect("input key");

	let Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-state-authority",
		"publish",
		&format!("{}@{}@{}", Domain_ID, Version, Generator),
	)
	.With_Input(&Input.0)
	.With_Configuration(
		&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-state-authority-publish"),
			("section", "Target/Knowledge.redb#DerivedStateAuthority"),
		]),
	);

	let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&["Target/Knowledge.redb#DerivedStateAuthority"],
	);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.StateAuthority",
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Outputs),
		Outputs,
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Hosted::Stage::Cache::Record_With(
		&Manager,
		Root,
		&Identity,
		&Marker,
		|Output| {
			::Generator::Provenance::Digest::Section::Read_Stage::Fn(
				Root, Output,
			)
		},
	));

	let Object = Hosted::Stage::Cache::Object_Path(
		&Manager,
		&Marker.Outputs[0].Digest,
	)
	.expect("section object path");

	assert!(Object.is_file());

	// Clearing the section: Publish verifies and restores the recorded
	// object, then reports the hit with Ok(0).
	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&[],
	)
	.expect("clear rows");

	assert_eq!(Publish(Root).expect("restored publish"), 0);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store_Path,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		)
		.expect("restored rows"),
		vec![Row()]
	);

	// A corrupt object refuses the restore; the synthetic root then fails
	// the derivation instead of reporting current.
	std::fs::write(&Object, b"poisoned").expect("corrupt section object");

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&[],
	)
	.expect("clear rows again");

	assert!(Publish(Root).is_err());
}

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Version::Const as Version;
use crate::Constant::Inputs::Const as Inputs;
use crate::Derived::Publish::Fn as Publish;
use crate::Domain::Struct::Struct as Domain;
use crate::Model::Input::Struct::Struct as Input;
use crate::Model::Input::Struct::Struct as StateAuthorityInput;
use crate::Model::Report::Output::Struct::Struct as Output;
use crate::Test::Support::Row::Fn as Row;
use crate::Test::Support::Temp::Fn as Temp;
