//! # Oracle::Scan::Corpus::Proxies: the proxy binding count
//!
//! ## Contract
//!
//! - `Struct::Proxies(&self) -> usize`: the number of proxy bindings the scan
//!   observed.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan::Corpus`; the parent module owns the shared
//!   contract.

impl ScanCorpus {

	/// The number of proxy bindings the scan observed.
	pub fn Proxies(&self) -> usize {
		self.Modules.iter().map(|Each| Each.Proxies.len()).sum()
	}
}

use super::ScanCorpus;
