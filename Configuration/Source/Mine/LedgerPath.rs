//! # Mine::LedgerPath: the default ledger path
//!
//! ## Contract
//!
//! - `Fn(<Base>) -> PathBuf`: default ledger path `Base/Ledger.jsonl`.
//! - `MUST` join `Ledger.jsonl` under the base (mechanism: `join`).
//!
//! ## Limits
//!
//! - Does not create the file or its parent; it only names the path.

use std::{
	path::Path,
	path::PathBuf,
};

/// The default ledger path a caller may pass (no path is hardcoded here).
pub fn Fn(Base:&Path) -> PathBuf { Base.join("Ledger.jsonl") }
