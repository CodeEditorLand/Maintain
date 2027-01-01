//! # Build::Driver::Procedure::Handler: One hook handler: a pure function of the run context.

/// One hook handler: a pure function of the run context.
pub type ProcedureHandlerType<Context> = fn(&Context) -> Result<Outcome, String>;

use crate::Build::Driver::Procedure::{
	Outcome::ProcedureOutcomeRow as Outcome,
};

use self::ProcedureHandlerType as Handler;
