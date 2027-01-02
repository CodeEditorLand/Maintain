//! # Build::Driver::Substitute::Pipeline::Handler_For: resolve one substitution hook to its handler, or `None` when the hook is not one of the six non-retire hooks the runner wires

/// Resolve one substitution hook to its handler, or `None` when the hook is
/// not one of the six non-retire hooks the runner wires.
pub fn Fn(Hook: &str) -> Option<Handler<Context>> {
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

use crate::Build::Driver::{
	Procedure::Handler::ProcedureHandlerType as Handler,
	Substitute::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Contract::Fn as Contract,
			Lower::Fn as Lower,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
			Wire::Fn as Wire,
		},
	},
};
use self::Fn as Handler_For;
