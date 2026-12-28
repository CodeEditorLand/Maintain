//! # Knowledge::Record::Artefact::Key: the store key Element/Kind
//!
//! ## Contract
//!
//! - `Fn(&Type) -> String`: the store key `Element/Kind`.
//!
//! ## Limits
//!
//! - One artefact per element and kind.

impl Type {

	/// The store key: one artefact per element and kind.
	pub fn Key(&self) -> String { format!("{}/{}", self.Element, self.Kind) }
}

use super::Type;
