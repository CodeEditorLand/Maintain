//! # Derive::Handler::Extract::Read::Read: The one parse and selection pass shared by `Fn` and `Join`.
//!
//! ## Contract
//!
//! - `Fn`: The one parse and selection pass shared by `Fn` and `Join`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Read`; the parent module owns the shared contract.

use crate::Derive::Handler::Override;
use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Record::Wires::Struct as Wires;

use crate::Derive::Handler::Extract::Read::ModuleOf::Fn as ModuleOf;

use crate::Derive::Handler::Extract::Record::Collector::Struct as Collector;

/// The one parse and selection pass shared by `Fn` and `Join`.
pub(crate) fn Fn(
	Text:&str,

	Path:&str,

	Wires:Option<&Wires>,
) -> Result<Vec<crate::Derive::Handler::Project::Handler::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Module = ModuleOf(Path);

	let mut Collector = Collector {
		File:Path.to_string(),

		Module,

		Wires,

		Found:Vec::new(),

		Unresolved:Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	if !Collector.Unresolved.is_empty() {
		let mut Unresolved = Collector.Unresolved;

		Unresolved.sort();

		Unresolved.dedup();

		return Err(Unresolved
			.into_iter()
			.map(|Module| {
				format!(
					"{Path}: unresolved ARRT wire for module `{Module}` (no \
					 unique vocabulary/channel match and no \
					 Derive::Handler::Override row)"
				)
			})
			.collect());
	}

	Ok(Collector.Found)
}
