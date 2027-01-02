//! # StateAuthority::Render::TypeScript: render the typed TypeScript projection consumed by Sky static tests

/// Render the typed TypeScript projection consumed by Sky's static test.
pub fn Fn(Output: &Output) -> String {
	let mut Text = Hosted::Provenance::Emit::Generator::New(
		Generator, Version, Domain_ID, Regen,
	)
	.Code_Preamble(Some(Output.Digest.as_str()), &[]);

	Text.push_str("export const StateAuthorityMatrix = ");

	Text.push_str(
		&serde_json::to_string(Output)
			.expect("serialize StateAuthority matrix"),
	);

	Text.push_str(" as const;\n\n");

	Text.push_str(
		"export type StateAuthorityMatrixShape =\n\ttypeof StateAuthorityMatrix;\n",
	);

	Text
}

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Regen::Const as Regen;
use crate::Constant::Identity::Version::Const as Version;
use crate::Model::Report::Output::Struct::Struct as Output;
