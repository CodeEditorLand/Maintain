//! # Derive::Track::Extract::Module: Read one domain module and the two functions a domain must carry.
//!
//! ## Contract
//!
//! - `Fn`: read one domain's `<Name>/Matches.rs` and `<Name>/CreateEffect.rs`
//!   leaves and the two `Fn` functions a domain must carry.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract`; the parent module owns the shared
//!   contract.

use std::path::Path;

use crate::Derive::Track::Extract::Dispatcher::Function::Fn as Function;
use crate::Derive::Track::Extract::Dispatcher::Read::Fn as Read;
use crate::Derive::Track::Extract::Form::Arms::Fn as Arms;
use crate::Derive::Track::Extract::Form::Forms::Fn as Forms;
use crate::Derive::Track::Project::Domain;

/// Read one domain's `Matches.rs` and `CreateEffect.rs` leaves and the two
/// `Fn` functions a domain must carry.
pub(crate) fn Fn(Base:&Path, Name:&str) -> Result<Domain::Struct, Vec<String>> {
	let Matches = Read(&Base.join(Name).join("Matches.rs"))?;

	let Predicate = match Function(&Matches, "Fn") {
		Some(Each) => Forms(Each.block.stmts.as_slice()),

		None => {
			return Err(vec![format!("`{Name}` has no `Matches::Fn` function")]);
		},
	};

	let OperationFile = Read(&Base.join(Name).join("CreateEffect.rs"))?;

	let Operation = match Function(&OperationFile, "Fn") {
		Some(Each) => Arms(Each.block.stmts.as_slice()),

		None => {
			return Err(vec![format!(
				"`{Name}` has no `CreateEffect::Fn` function"
			)]);
		},
	};

	Ok(Domain::Struct {
		Name:Name.to_string(),

		// Replaced by the caller with the module's position in the plan.
		Operation,

		Order:0,

		Predicate,
	})
}
