//! # Test::StageCache::Support::StateAuthority::Prepare_StateAuthority_Root: Seed a scratch StateAuthority root and optionally record its marker.

/// Seed a scratch StateAuthority root and optionally record its marker.
pub(crate) fn Fn(Root: &Path, Record_Marker: bool) -> Identity {
	for &Relative in ::StateAuthority::Constant::Inputs::Const {
		Scratch::Write::Fn(Root, Relative, "// fixture input\n");
	}

	let Store = Store_Path(Root);

	Store::Lifecycle::Event::Write(&Store, &[]).expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
		&[MainThread_Row()],
	)
	.expect("seed MainThreadProtocol rows");

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&[StateAuthority_Row("Authority")],
	)
	.expect("seed StateAuthority rows");

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain::Struct::Struct>(
			&::StateAuthority::Model::Input::Struct::Struct::New(Root),
		)
		.expect("state authority input key");

	let Identity = Identity::New(
		"maintain-state-authority",
		"publish",
		&format!(
			"{}@{}@{}",
			::StateAuthority::Constant::Identity::Domain_ID::Const,
			::StateAuthority::Constant::Identity::Version::Const,
			::StateAuthority::Constant::Identity::Generator::Const
		),
	)
	.With_Input(&Key.0)
	.With_Configuration(
		&Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-state-authority-publish"),
			("section", StateAuthority_Section),
		]),
	);

	if Record_Marker {
		let Outputs = Generator::Provenance::Digest::Declared::Outputs::Fn(
			Root,
			&[StateAuthority_Section],
		);

		let Digest = Digest_Outputs(&Outputs);

		let Marker =
			Marker::New("Maintain.StateAuthority", &Identity, &Digest, Outputs);

		assert!(Hosted::Stage::Cache::Record(
			&Manager_Of(Root),
			Root,
			&Identity,
			&Marker
		));
	}

	Identity
}

use std::path::Path;

use Hosted::Stage::Cache::{Digest_Outputs, Identity, Manager_Of, Marker};

use TestSupport::{Scratch};

use crate::Support::Common::Store_Path::Fn as Store_Path;
use crate::Support::StateAuthority::MainThread_Row::Fn as MainThread_Row;
use crate::Support::StateAuthority::StateAuthority_Row::Fn as StateAuthority_Row;
use crate::Support::StateAuthority::StateAuthority_Section::Const as StateAuthority_Section;
