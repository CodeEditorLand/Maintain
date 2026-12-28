//! # Build::Driver::Substitute::Pipeline::Handler_For: Resolve one substitution hook to its handler, or `None` when the hook is

/// Resolve one substitution hook to its handler, or `None` when the hook is
/// not one of the six non-retire hooks the runner wires.
pub fn Fn(Hook:&str) -> Option<Handler<Context>> {

	match Hook {
		"resolve" => Some(Resolve as Handler<Context>),

		"contract" => Some(Contract as Handler<Context>),

		"lower" => Some(Lower as Handler<Context>),

		"wire" => Some(Wire as Handler<Context>),

		"verify" => Some(Verify as Handler<Context>),

		"settle" => Some(Settle as Handler<Context>),

		_ => None,
	}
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
		Pipeline::{CLI::Fn as CLI, Run::Fn as Run},
		Render::{
			Ident::Fn as Ident,
			Member_Name::Fn as Member_Name,
			Rust_Type::Fn as Rust_Type,
			Visible::Fn as Visible,
			Write_Contract::Fn as Write_Contract,
		},
	},
};

use self::Fn as Handler_For;
