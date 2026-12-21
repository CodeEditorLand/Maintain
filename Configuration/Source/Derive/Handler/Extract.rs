//! # Derive::Handler::Extract: every handler symbol in one module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Handler::Struct>, Vec<String>>`:
//!   parses the Rust source and returns one record per handler export, in
//!   source order: a legacy `pub async fn handle_*` item with the wire name
//!   `Project::Wire` derives, and a Mountain ARRT `pub [async] fn Fn` / `pub
//!   [async] fn Route` export under `WindServiceHandlers` with its `::`-joined
//!   module path in `Module` and the path-derived wire name.
//! - `MUST` recognise the symbol by its syntax (`syn::ItemFn`, `pub`
//!   visibility, name), never by regex (mechanism: `syn` visitor).
//! - `MUST` keep the declaration order of the file (mechanism: `Vec`).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - ARRT exports are recognised only when `Path` is under
//!   `WindServiceHandlers/`; a file outside that tree yields no ARRT row.
//! - The ARRT wire name is derived from the module path alone (first segment
//!   lower-first, later segments camel-cased and `:`-joined, with a repeated
//!   leading segment stripped), so it matches `commands:execute` and
//!   `terminal:create` but not wires that differ in spelling (`localPty:*`,
//!   `textfile:*`); the dispatch join (`Extract::Calls`/`Join`) is the exact
//!   authority and is not implemented here.
//! - Does not descend into trait default bodies or closures; only item
//!   functions (including those nested in modules and `impl` blocks).
//!
//! Cohesive mechanism: `Fn` and the private `Collector` visitor are one
//! selection pass over the parsed file.

use super::Project::{Handler, Wire};

/// The directory segment that marks Mountain's ARRT handler tree.
const Tree:&str = "WindServiceHandlers/";

/// The ARRT export names a handler module answers with.
const Exports:[&str; 2] = ["Fn", "Route"];

/// Read every handler symbol in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Handler::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Module = ModuleOf(Path);

	let mut Collector =
		Collector { File:Path.to_string(), Module, Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

/// The `::`-joined module path of a file under the ARRT handler tree.
fn ModuleOf(Path:&str) -> Option<String> {
	let Rest = Path.split_once(Tree)?.1;

	let Stem = Rest.strip_suffix(".rs").unwrap_or(Rest);

	if Stem.is_empty() || Stem.split('/').any(str::is_empty) {
		return None;
	}

	Some(Stem.split('/').collect::<Vec<&str>>().join("::"))
}

/// Derive the wire name from one ARRT module path (`Commands::Execute` ->
/// `commands:execute`, `Terminal::TerminalCreate` -> `terminal:create`).
fn WireOf(Module:&str) -> String {
	let Segments:Vec<&str> = Module.split("::").collect();

	let mut Out = String::new();

	for (Index, Segment) in Segments.iter().enumerate() {
		if Index == 0 {
			let mut Chars = Segment.chars();

			if let Some(First) = Chars.next() {
				Out.extend(First.to_lowercase());

				Out.push_str(Chars.as_str());
			}

			continue;
		}

		let Stripped = if Index == 1 {
			Segment.strip_prefix(Segments[0]).unwrap_or(Segment)
		} else {
			Segment
		};

		let Stripped = if Stripped.is_empty() { Segment } else { Stripped };

		Out.push(':');

		let mut Chars = Stripped.chars();

		if let Some(First) = Chars.next() {
			Out.extend(First.to_lowercase());

			Out.push_str(Chars.as_str());
		}
	}

	Out
}

/// The one selection pass over the parsed file.
struct Collector {
	/// The repository-relative file the symbols were read from.
	File:String,

	/// The `::`-joined ARRT module path, when the file is under the tree.
	Module:Option<String>,

	/// The symbols found, in source order.
	Found:Vec<Handler::Struct>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
	/// Record one item function whose spelling is a handler symbol.
	fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
		let Name = Node.sig.ident.to_string();

		if matches!(Node.vis, syn::Visibility::Public(_)) {
			if Node.sig.asyncness.is_some() && Name.starts_with("handle_") {
				self.Found.push(Handler::Struct {
					FunctionName:Name.clone(),

					WireName:Wire::Fn(&Name),

					File:self.File.clone(),

					Module:String::new(),
				});
			} else if let Some(Module) = self.Module.as_deref() {
				if Exports.contains(&Name.as_str()) {
					self.Found.push(Handler::Struct {
						FunctionName:Name.clone(),

						WireName:WireOf(Module),

						File:self.File.clone(),

						Module:Module.to_string(),
					});
				}
			}
		}

		syn::visit::visit_item_fn(self, Node);
	}
}
