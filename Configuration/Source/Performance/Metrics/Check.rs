//! # Performance::Metrics::Check: check the stored metrics report against the stored baseline
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<(), String>`: check the stored metrics report against the stored baseline when both exist through `Performance::Metrics::Budget::Check::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Check the stored metrics report against the stored baseline when both exist.
pub fn Fn(Root: &std::path::Path) -> Result<(), String> {
	let Some(Report) = Read_Report(Root)? else {
		return Ok(());
	};

	let Some(Baseline) = Read_Baseline(Root)? else {
		return Ok(());
	};

	super::Budget::Check::Fn(&Report, &Baseline)
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Store::Baseline::Read as Read_Baseline;
use crate::Performance::Metrics::Store::Report::Read as Read_Report;
