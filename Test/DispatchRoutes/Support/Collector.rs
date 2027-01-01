//! # Test::DispatchRoutes::Support::Collector: Visit one AST and collect paths and match-arm literal patterns.

/// Visit one AST and collect paths and match-arm literal patterns.
pub(crate) struct SupportCollectorRow {
	pub(crate) Out: crate::Support::Extracted::SupportExtracted,
}

#[path = "Collector/ImplVisit.rs"]
pub mod ImplVisit;
