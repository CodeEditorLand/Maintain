//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector::Expand: The concrete `sky://` wires a target names.
//!
//! ## Contract
//!
//! - `Method `Expand``: the concrete `sky://` wires a target names; a `format!`
//!   prefix expands to every `Events` wire that starts with it.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector`; the
//!   parent module owns the shared contract.

impl RustRustCollector<'_> {
	/// The concrete `sky://` wires a target names; a `format!` prefix expands
	/// to every `Events` wire that starts with it.
	pub fn Expand(&self, Target: &Target) -> Vec<String> {
		match Target {
			Target::Wire(Wire) => {
				if Wire.starts_with("sky://") {
					vec![Wire.clone()]
				} else {
					Vec::new()
				}
			},

			Target::Prefix(Prefix) => {
				let mut Wires: Vec<String> = Vec::new();

				for Each in self
					.Events
					.iter()
					.filter(|Each| Each.Wire.starts_with(Prefix))
				{
					let Suffix = &Each.Wire[Prefix.len()..];

					if !self.Suffixes.is_empty()
						&& !self
							.Suffixes
							.iter()
							.any(|Candidate| Candidate.as_str() == Suffix)
					{
						continue;
					}

					if !Wires.contains(&Each.Wire) {
						Wires.push(Each.Wire.clone());
					}
				}

				Wires
			},

			Target::Many(Each) => {
				let mut Wires: Vec<String> = Vec::new();

				for Each in Each {
					for Wire in self.Expand(Each) {
						if !Wires.contains(&Wire) {
							Wires.push(Wire);
						}
					}
				}

				Wires
			},
		}
	}
}

use crate::SkyChannel::Extract::Emit::{
	Rust::RustCollector::RustRustCollector,
	Target::Enum as Target,
};
