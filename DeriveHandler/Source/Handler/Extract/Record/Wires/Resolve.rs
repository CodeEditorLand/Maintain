//! # DeriveHandler::Handler::Extract::Record::Wires::Resolve: resolve one `::`-joined ARRT module path to its vocabulary or channel wire, trying shorter suffixes
//!
//! ## Contract
//!
//! - `Method `Resolve``: resolve one `::`-joined ARRT module path to its
//!   vocabulary or channel wire, trying the whole path then each shorter
//!   suffix.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Record::Wires`; the parent
//!   module owns the shared contract.

impl RecordWires {
	/// Resolve one `::`-joined ARRT module path to its vocabulary or channel
	/// wire, trying the whole path then each shorter suffix, so a category
	/// prefix added by decomposition does not hide the authored module name.
	pub fn Resolve(&self, Module: &str) -> Option<String> {
		let Segments: Vec<&str> = Module.split("::").collect();

		for Index in 0..Segments.len() {
			let Key = Normalise(&Segments[Index..].join("::"));

			// A short leaf (`Get`, `Set`) is too generic to stand alone.
			if Index + 1 == Segments.len() && Key.len() < 8 {
				continue;
			}

			if let Some(Wire) = self.Map.get(&Key) {
				return Some(Wire.clone());
			}
		}

		None
	}
}

use crate::Handler::{
	Extract::{Read::Normalise::Fn as Normalise, Record::Wires::RecordWires},
	Project::{Handler, Wire},
};
