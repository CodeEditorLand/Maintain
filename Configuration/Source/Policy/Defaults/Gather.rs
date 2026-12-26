//! # Policy::Defaults::Gather: Copy a constant list into the owned list the policy holds.
//!
//! ## Contract
//!
//! - `Fn`: Copy a constant list into the owned list the policy holds.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Defaults`; the parent module owns the shared
//!   contract.

/// Copy a constant list into the owned list the policy holds.
pub fn Fn(Items:&[&str]) -> Vec<String> {

	Items.iter().map(|Item| Item.to_string()).collect()
}
