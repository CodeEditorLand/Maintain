//! # Performance::Metrics::Store::Baseline: store and read the metrics baseline in the performance namespace
//!
//! ## Contract
//!
//! - `Write(Root, Report::Row::Struct) -> Result<(), String>`: store one
//!   metrics baseline in the existing `performance` stage-cache namespace.
//! - `Read(Root) -> Result<Option<Report::Row::Struct>, String>`: read the
//!   stored metrics baseline; miss or stale is `None`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Store one metrics baseline in the existing `performance` stage-cache
/// namespace.
pub fn Write(Root: &std::path::Path, Report: &Report) -> Result<(), String> {
	::PerformanceCore::Store::Write_As(
		Root,
		::PerformanceCore::Contract::Metrics_Baseline_Name,
		Report,
	)
}

/// Read the stored metrics baseline; miss or stale is `None`.
pub fn Read(Root: &std::path::Path) -> Result<Option<Report>, String> {
	::PerformanceCore::Store::Read_As(
		Root,
		::PerformanceCore::Contract::Metrics_Baseline_Name,
	)
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
