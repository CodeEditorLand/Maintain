//! # Contract::Tests::Support::Sample_Output: one rendered schema output over the authored types

/// One rendered schema output over the authored types.
pub(crate) fn Fn() -> Output {
	let Types = Facts::Types();

	let Digest = Facts::Schema_Digest(&Types);

	Output {
		Schema: String::from(Output_Schema),

		Source_Digest: Digest,

		Types,

		TypeScript_Path: String::from(Render::TypeScript_Path::Const),

		Rust_Path: String::from(Render::Rust_Path::Const),

		Checks: Vec::new(),

		Problems: Vec::new(),
	}
}

use crate::Contract::{
	Facts,
	Model::{Output, Output_Schema},
	Render,
};
