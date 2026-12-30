//! # DeriveHandler::Handler::Override::Fn: The explicit wire for one ARRT module path, when the table names it.
//!
//! ## Contract
//!
//! - `Fn`: The explicit wire for one ARRT module path, when the table names it.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Override`; the parent module owns the shared
//!   contract.

/// The explicit wire for one ARRT module path, when the table names it.
pub fn Fn(Module:&str) -> Option<&'static str> {
	for (Each, Wire) in Table {
		if *Each == Module {
			return Some(*Wire);
		}
	}

	None
}

use crate::Handler::Override::Table::Const as Table;
