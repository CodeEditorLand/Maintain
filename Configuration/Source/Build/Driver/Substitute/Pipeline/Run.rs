//! # Build::Driver::Substitute::Pipeline::Run: Fold the substitution plan through `Store::Workflow::Procedure::Advance::Fn`: one

/// Fold the substitution plan through
/// `Store::Workflow::Procedure::Advance::Fn`: one handler call per step in
/// order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns the steps
/// folded so far and the first refusal, or `Ok(())` when every step ran.
pub fn Fn(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {

	crate::Build::Driver::Procedure::Run::Fn(
		Plan,

		Context,

		Handler_For,

		"substitute",
	)
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Build::Driver::{
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
	Substitute::{
		Contract::{
			Context::Struct as Context,
			Modifiers::Const as Modifiers,
			Producer::Const as Producer,
		},
		Hook::{
			Contract::Fn as Contract,
			Lower::Fn as Lower,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
			Wire::Fn as Wire,
		},
		Pipeline::{CLI::Fn as CLI, Handler_For::Fn as Handler_For},
		Render::{
			Ident::Fn as Ident,
			Member_Name::Fn as Member_Name,
			Rust_Type::Fn as Rust_Type,
			Visible::Fn as Visible,
			Write_Contract::Fn as Write_Contract,
		},
	},
};

use self::Fn as Run;
