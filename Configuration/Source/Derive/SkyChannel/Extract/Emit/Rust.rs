//! # Derive::SkyChannel::Extract::Emit::Rust: Read every `sky://` emit call site in one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: read every `sky://` emit call site in one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit`; the parent module owns
//!   the shared contract.

/// Read every `sky://` emit call site in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Emit::Struct>, Vec<String>> {
	// Legacy unreachable handlers are retained as reference only; they are not
	// live provenance for a channel.
	if Legacy(Text) {
		return Ok(Vec::new());
	}

	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Consts = Collect_Consts(&Source, Events);

	let Tuples = Collect_Tuples(&Source, Events, &Consts);

	let Suffixes = Collect_Suffixes(&Source, Events);

	let mut Collector = RustCollector_Row {
		File:Path.to_string(),

		Found:Vec::new(),

		Events,

		Consts:&Consts,

		Tuples:&Tuples,

		Suffixes:&Suffixes,

		Scopes:Vec::new(),
	};

	// A VSCodeAPI tile names its relay event in a module-level `EVENT` const;
	// that declaration is the live caller's provenance even though the actual
	// emit happens in the relay layer.
	if let Some(Enum::Wire(Wire)) = Consts.get("EVENT") {
		if Wire.starts_with("sky://") {
			Collector.Found.push(Emit::Struct {
				File:Path.to_string(),

				Name:Wire.clone(),
			});
		}
	}

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

#[path = "Rust/MacroTokens.rs"]
pub mod MacroTokens;

#[path = "Rust/RustCollector.rs"]
pub mod RustCollector;

#[path = "Rust/Visit_Group.rs"]
pub mod Visit_Group;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Collect::Collect_Consts::Fn as Collect_Consts;
use crate::Derive::SkyChannel::Extract::Emit::Collect::Collect_Tuples::Fn as Collect_Tuples;
use crate::Derive::SkyChannel::Extract::Emit::Legacy::Fn as Legacy;
use crate::Derive::SkyChannel::Extract::Emit::Rust::RustCollector::Struct as RustCollector_Row;
use crate::Derive::SkyChannel::Extract::Emit::Suffix::Collect_Suffixes::Fn as Collect_Suffixes;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum;
use crate::Derive::SkyChannel::Project::Emit;
