//! # Build::Pipeline::Digest::StateAuthority_Inputs_Digest: digest the
//! StateAuthority stage semantic inputs

pub(crate) fn Fn(Root: &Path) -> Option<String> {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain::Struct::Struct>(&::StateAuthority::Model::Input::Struct::Struct::New(Root))
		.ok()?;

	let Output = Ledger_Outputs_Digest(
		Root,
		"Maintain.StateAuthority",
		&[
			"Target/Knowledge.redb#DerivedStateAuthority",
			::StateAuthority::Constant::Identity::TS_Artifact::Const,
		],
	);

	Some(Combine(&[&Key.0, &Output]))
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::{
		Combine::Fn as Combine,
		Ledger_Outputs_Digest::Fn as Ledger_Outputs_Digest,
	},
};
