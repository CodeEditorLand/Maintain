//! # Derive::Handler::Extract::Record::Wires::Resolve: Resolve one `::`-joined ARRT module path to its vocabulary or channel
//!
//! ## Contract
//!
//! - `Method `Resolve``: Resolve one `::`-joined ARRT module path to its vocabulary or channel
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Record::Wires`; the parent module owns the shared contract.

impl Struct {
	/// Resolve one `::`-joined ARRT module path to its vocabulary or channel
	/// wire, trying the whole path then each shorter suffix, so a category
	/// prefix added by decomposition does not hide the authored module name.
	pub(crate) fn Resolve(&self, Module:&str) -> Option<String> {
		let Segments:Vec<&str> = Module.split("::").collect();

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

use crate::Derive::Handler::Override;
use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Record::Wires::Struct;

use crate::Derive::Handler::Extract::Read::Normalise::Fn as Normalise;
