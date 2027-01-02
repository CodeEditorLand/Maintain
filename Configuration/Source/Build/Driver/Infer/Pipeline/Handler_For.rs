//! # Build::Driver::Infer::Pipeline::Handler_For: resolve one inference hook to its handler, or `None` when the hook is not one of the seven non-retire hooks the runner wires

/// Resolve one inference hook to its handler, or `None` when the hook is not
/// one of the seven non-retire hooks the runner wires.
pub fn Fn(Hook: &str) -> Option<Handler<Context>> {
	match Hook {
		"scan" => Some(Scan as Handler<Context>),

		"parse" => Some(Parse as Handler<Context>),

		"extract" => Some(Extract as Handler<Context>),

		"lower" => Some(Lower as Handler<Context>),

		"project" => Some(Project as Handler<Context>),

		"verify" => Some(Verify as Handler<Context>),

		"settle" => Some(Settle as Handler<Context>),

		_ => None,
	}
}

use crate::Build::Driver::{
	Infer::{
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Extract::Fn as Extract,
			Lower::Fn as Lower,
			Parse::Fn as Parse,
			Project::Fn as Project,
			Scan::Fn as Scan,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
		},
	},
	Procedure::Handler::ProcedureHandlerType as Handler,
};
use self::Fn as Handler_For;
