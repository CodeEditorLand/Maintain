//! # Derive::Implementation::Derive::Render: render the implementation-state ledger text
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<String, String>`: derive
//!   the ledger and serialise it through
//!   `Tabular::Record::JSON::Encode::Tabbed` with one trailing newline.
//!
//! ## Limits
//!
//! - Does not write; `Write::Fn`, the CLI and the gate compare the rendered
//!   text.

/// Render the implementation-state ledger text.
///
/// # Errors
///
/// Returns `Err` when the derivation fails or the ledger cannot be serialised.
pub fn Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<String, String> {

	let Ledger = super::Fn::Fn(LandRoot, InFlight)?;

	let Text = Tabular::Record::JSON::Encode::Tabbed::Fn(&Ledger)
		.map_err(|Why| format!("implementation: cannot serialise: {Why}"))?;

	Ok(Hosted::Line::End::Fn(&Text))
}

use std::path::Path;

use crate::Derive::Implementation::Record::State::Flight::Struct as Flight;
