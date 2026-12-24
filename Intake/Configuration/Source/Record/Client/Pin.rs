//! # Intake::Record::Client::Pin: the pinned upstream revision
//!
//! ## Contract
//!
//! - `Struct::Pin(&self) -> &str`: the pinned upstream revision.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.

use super::Struct;

impl Struct {
	/// The pinned upstream revision.
	pub fn Pin(&self) -> &str { &self.Pin }
}
