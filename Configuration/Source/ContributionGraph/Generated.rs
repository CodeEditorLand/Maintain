//! # ContributionGraph::Generated: the compiled typed contribution tables
//!
//! ## Contract
//!
//! - Includes the generated `Configuration/Generated/ContributionGraph.rs`
//!   projection as `Table` so its row tables, ID constants and gate functions
//!   are compiled into Maintain and consumed by `Gate::Check`.
//!
//! ## Limits
//!
//! - Generated file; regenerate through the contribution graph domain rather
//!   than editing the included module.

#[path = "../../Generated/ContributionGraph.rs"]
pub mod Table;
