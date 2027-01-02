//! # DeriveHandler::Handler::Extract::Read::Read: The one parse and selection pass shared by `Fn` and `Join`.
//!
//! ## Contract
//!
//! - `Fn`: The one parse and selection pass shared by `Fn` and `Join`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Read`; the parent module
//!   owns the shared contract.

/// The one parse and selection pass shared by `Fn` and `Join`.
pub fn Fn(
	Text: &str,

	Path: &str,

	Wires: Option<&Wires>,
) -> Result<Vec<crate::Handler::Project::Handler::ProjectHandlerRow>, Vec<String>>
{
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Module = ModuleOf(Path);

	let mut Collector = Collector {
		File: Path.to_string(),

		Module,

		Wires,

		Found: Vec::new(),

		Unresolved: Vec::new(),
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
					 unique vocabulary/channel match and no Descriptor handler pin)"
				)
			})
			.collect());
	}

	Ok(Collector.Found)
}

use crate::Handler::{
	Extract::{
		Read::ModuleOf::Fn as ModuleOf,
		Record::{
			Collector::RecordCollector as Collector,
			Wires::RecordWires as Wires,
		},
	},
	Project::Handler,
};
