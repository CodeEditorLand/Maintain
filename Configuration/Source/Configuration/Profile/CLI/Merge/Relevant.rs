//! # Configuration::Profile::CLI::Merge::Relevant: whether `Key` belongs to the build or run environment: a workbench flag or a member of any extra key set
//!
//! ## Contract
//!
//! - `Fn`: whether `Key` belongs to the build or run environment: a workbench
//!   flag or a member of any extra key set.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Merge`; the parent module owns
//!   the shared contract.

/// Whether `Key` belongs to the build or run environment: a workbench flag or
/// a member of any extra key set.
pub fn Fn(Key: &str, Sets: &[&[&str]]) -> bool {
	if ::RunWorkbench::Names::Const.contains(&Key) {
		return true;
	}

	Sets.iter().any(|Set| Set.contains(&Key))
}
