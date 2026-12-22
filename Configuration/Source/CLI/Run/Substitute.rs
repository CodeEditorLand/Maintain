//! # CLI::Run::Substitute: Run the substitution procedure (`Procedure/Substitute`) for one service.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <DryRun>) -> Type<()>`: the `Substitute` verb: Run the
//!   substitution procedure (`Procedure/Substitute`) for one service.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Run the substitution procedure (`Procedure/Substitute`) for one service.
pub fn Fn(Service:String, DryRun:bool) -> Type<()> {

	crate::Build::Substitute::CLI(&Service, DryRun)
}
