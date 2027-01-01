//! # Inventory::Fork::Array: Print the array the transfer scripts paste.
//!
//! ## Contract
//!
//! - `Fn`: Print the array the transfer scripts paste.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Fork`; the parent module owns the shared contract.

/// Print the array the transfer scripts paste.
pub fn Fn(Org: &str, All: &[String]) {
	println!("# ── {} forks ──", Org);

	println!("REPOS_EXTRA=(");

	for Name in All {
		println!("    {}", Name);
	}

	println!(")");

	println!("  forks\t{}", All.len());
}
