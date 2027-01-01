//! # Oracle::Scan::Corpus::Declarations: the declaration count
//!
//! ## Contract
//!
//! - `Struct::Declarations(&self) -> usize`: the number of declarations the
//!   scan observed.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan::Corpus`; the parent module owns the shared
//!   contract.

impl ScanCorpus {

	/// The number of declarations the scan observed.
	pub fn Declarations(&self) -> usize {
		self.Modules.iter().map(|Each| Each.Declarations.len()).sum()
	}
}

use super::ScanCorpus;
