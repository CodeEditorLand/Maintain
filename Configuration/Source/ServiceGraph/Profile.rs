//! # ServiceGraph::Profile: per-profile reachability input
//!
//! ## Contract
//!
//! - `Struct`: `ReachableSides` (for example `browser`, `node`, `both`),
//!   `DisabledModules`, and `IncludeUnknown`. `Default` is an empty selection.
//!
//! ## Limits
//!
//! - The caller supplies the profile selection; this module does not read the
//!   build profile/feature matrix itself.

/// Per-profile reachability selection.
#[derive(Debug, Clone, Default)]
pub struct Struct {

	pub ReachableSides:Vec<String>,

	pub DisabledModules:Vec<String>,

	pub IncludeUnknown:bool,
}
