//! # Derive::Handler::Extract: every handler symbol in one module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Handler::Struct>, Vec<String>>`:
//!   parses the Rust source and returns one record per handler export, in
//!   source order: a legacy `pub async fn handle_*` item with the wire name
//!   `Project::Wire` derives, and a Mountain ARRT `pub [async] fn Fn` / `pub
//!   [async] fn Route` export under `WindServiceHandlers` with its `::`-joined
//!   module path in `Module` and the resolved, pinned or path-derived wire
//!   name.
//! - `MUST` recognise the symbol by its syntax (`syn::ItemFn`, `pub`
//!   visibility, name), never by regex (mechanism: `syn` visitor).
//! - `MUST` keep the declaration order of the file (mechanism: `Vec`).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `Result`).
//! - `MUST` refuse an ARRT export whose module has no unique vocabulary/channel
//!   match and no `Derive::Handler::Override` row (mechanism: the `Unresolved`
//!   collector and `Join`'s `Result`).
//!
//! ## Limits
//!
//! - ARRT exports are recognised only when `Path` is under
//!   `WindServiceHandlers/`; a file outside that tree yields no ARRT row.
//! - `Fn` path-derives an ARRT wire for fixtures; `Join` resolves it through
//!   a `Wires` table built from `Store::Vocabulary::IPC` and
//!   `Common::IPC::Channel` by alphanumeric lower-case name (so
//!   `LocalPTYCreateProcess` matches `Local_Pty_Create_Process`), then through
//!   the explicit `Derive::Handler::Override` table, and refuses a module with
//!   neither rather than inventing a path-derived wire.
//! - Does not descend into trait default bodies or closures; only item
//!   functions (including those nested in modules and `impl` blocks).
//!
//! Cohesive mechanism: `Fn` and the private `Collector` visitor are one
//! selection pass over the parsed file.

use std::collections::{HashMap, HashSet};

use super::{
	Override,
	Project::{Handler, Wire},
};

/// The directory segment that marks Mountain's ARRT handler tree.
const Tree:&str = "WindServiceHandlers/";

/// The ARRT export names a handler module answers with.
const Exports:[&str; 2] = ["Fn", "Route"];

/// The vocabulary and channel wire strings an ARRT handler can resolve to.
///
/// Keys are the alphanumeric lower-case spelling of a `Store::Vocabulary::IPC`
/// constant name or a `Channel::Enum` variant name, so acronym runs and
/// underscore spellings meet (`LocalPTYCreateProcess` and
/// `Local_Pty_Create_Process` both key as `localptycreateprocess`). A key
/// claimed by two different wires is dropped as ambiguous.
#[derive(Debug, Default)]
pub struct Wires {
	/// Normalised name to exact wire string.
	Map:HashMap<String, String>,
}

/// Read the vocabulary constant names and the channel variant names into a
/// wire table.
///
/// The vocabulary source is read as Rust and only the `pub const` string
/// literals under `mod IPC` are taken; the channel source is read through
/// `Derive::Channel::Extract` so the `Variant => "wire"` table keeps one
/// owner. An unparseable source yields an empty table rather than an error;
/// `Join` then refuses an ARRT module that `Override` does not pin.
pub fn Wires(Vocabulary:&str, Channel:&str) -> Wires {
	let mut Map:HashMap<String, String> = HashMap::new();

	let mut Clashes:HashSet<String> = HashSet::new();

	let mut Add = |Name:&str, Wire:&str| {
		let Key = Normalise(Name);

		if Key.is_empty() || Clashes.contains(&Key) {
			return;
		}

		match Map.get(&Key) {
			Some(Existing) if Existing != Wire => {
				Map.remove(&Key);

				Clashes.insert(Key);
			},

			Some(_) => {},

			None => {
				Map.insert(Key, Wire.to_string());
			},
		}
	};

	if let Ok(Source) = syn::parse_file(Vocabulary) {
		for Item in &Source.items {
			if let syn::Item::Mod(Module) = Item {
				if !Module.ident.eq("IPC") {
					continue;
				}

				if let Some((_, Items)) = &Module.content {
					for Each in Items {
						if let syn::Item::Const(Constant) = Each {
							if let syn::Expr::Lit(Literal) = &*Constant.expr {
								if let syn::Lit::Str(Value) = &Literal.lit {
									Add(
										&Constant.ident.to_string(),
										&Value.value(),
									);
								}
							}
						}
					}
				}
			}
		}
	}

	if let Ok(Events) = crate::Derive::Channel::Extract::Fn(
		Channel,
		"Channel.rs",
		"DefineChannels",
	) {
		for Event in Events {
			Add(&Event.Variant, &Event.Wire);
		}
	}

	Wires { Map }
}

/// The alphanumeric lower-case spelling of a name, so acronym runs, camel
/// case and underscores normalise to the same key.
fn Normalise(Name:&str) -> String {
	Name.chars()
		.filter(|C:&char| C.is_alphanumeric())
		.flat_map(char::to_lowercase)
		.collect()
}

impl Wires {
	/// Resolve one `::`-joined ARRT module path to its vocabulary or channel
	/// wire, trying the whole path then its leaf segment.
	fn Resolve(&self, Module:&str) -> Option<String> {
		if let Some(Wire) = self.Map.get(&Normalise(Module)) {
			return Some(Wire.clone());
		}

		let LeafKey = Normalise(Module.rsplit("::").next().unwrap_or(Module));

		// A short leaf (`Get`, `Set`) is too generic to stand alone.
		if LeafKey.len() < 8 {
			return None;
		}

		self.Map.get(&LeafKey).cloned()
	}
}

/// Read every handler symbol in one Rust module, deriving ARRT wires from
/// the module path alone.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Handler::Struct>, Vec<String>> {
	Read(Text, Path, None)
}

/// Read every handler symbol in one Rust module, resolving ARRT wires
/// through a vocabulary/channel table or the explicit override table, and
/// refusing a module with neither.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or an ARRT export names a module
/// with no unique vocabulary/channel match and no override row.
pub fn Join(
	Text:&str,

	Path:&str,

	Wires:&Wires,
) -> Result<Vec<Handler::Struct>, Vec<String>> {
	Read(Text, Path, Some(Wires))
}

/// The one parse and selection pass shared by `Fn` and `Join`.
fn Read(
	Text:&str,

	Path:&str,

	Wires:Option<&Wires>,
) -> Result<Vec<Handler::Struct>, Vec<String>> {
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
struct Collector<'a> {
	/// The repository-relative file the symbols were read from.
	File:String,

	/// The `::`-joined ARRT module path, when the file is under the tree.
	Module:Option<String>,

	/// The vocabulary/channel wires to resolve an ARRT module against.
	Wires:Option<&'a Wires>,

	/// The symbols found, in source order.
	Found:Vec<Handler::Struct>,

	/// The ARRT module paths with neither a unique wire nor an override row.
	Unresolved:Vec<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {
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
					let WireName = match self.Wires {
						None => WireOf(Module),

						Some(Table) => {
							match Override::Fn(Module)
								.map(|Each| Each.to_string())
								.or_else(|| Table.Resolve(Module))
							{
								Some(Wire) => Wire,

								None => {
									self.Unresolved.push(Module.to_string());

									return;
								},
							}
						},
					};

					self.Found.push(Handler::Struct {
						FunctionName:Name.clone(),

						WireName,

						File:self.File.clone(),

						Module:Module.to_string(),
					});
				}
			}
		}

		syn::visit::visit_item_fn(self, Node);
	}
}
