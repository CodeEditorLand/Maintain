//! # DeriveHandler::Handler::Extract::Record::WireTable: Read the vocabulary constant names and the channel variant names into a
//!
//! ## Contract
//!
//! - `Fn`: Read the vocabulary constant names and the channel variant names
//!   into a wire table with empty dispatcher pins (fixtures and unit tests).
//! - `Derived`: the same table plus dispatcher-derived module pins from
//!   `Extract::Record::Dispatch::Pins`; used by CodegenSync Handler.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Record`; the parent module
//!   owns the shared contract.

/// Read the vocabulary constant names and the channel variant names into a
/// wire table.
///
/// The vocabulary source is read as Rust and only the `pub const` string
/// literals under `mod IPC` are taken; the channel source is read through
/// `DeriveChannel::Channel::Extract` so the `Variant => "wire"` table keeps one
/// owner. An unparseable source yields an empty table rather than an error;
/// `Derived` adds the dispatcher-derived pins and `Join` treats an ARRT module
/// that is neither pinned nor resolvable as a derived helper leaf.
pub fn Fn(Vocabulary: &str, Channel: &str) -> Wires {
	let mut Map: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Clashes: BBTreeSet<String> = BBTreeSet::new();

	let mut Add = |Name: &str, Wire: &str| {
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

	if let Ok(Events) = ::DeriveChannel::Channel::Extract::Fn::Fn(
		Channel,
		"Channel.rs",
		"DefineChannels",
	) {
		for Event in Events {
			Add(&Event.Variant, &Event.Wire);
		}
	}

	Wires { Map, Pins: BBTreeMap::new() }
}

/// Build the wire table and derive the ARRT module pins from the Mountain
/// dispatcher source (`Dispatch::Pins`), walking `Handler_Root` for the module
/// paths under the ARRT handler tree.
///
/// # Errors
///
/// Returns the dispatcher refusal (ambiguous wire, no exact wire for a
/// dispatched module, or unparseable dispatcher source).
pub fn Derived(
	Vocabulary: &str,

	Channel: &str,

	Dispatcher: &str,

	Handler_Root: &Path,
) -> Result<Wires, String> {
	let mut Table = Fn(Vocabulary, Channel);

	let mut Modules: Vec<String> = Vec::new();

	Walk(Handler_Root, Handler_Root, &mut Modules);

	Modules.sort();

	Modules.dedup();

	let Pins =
		super::Dispatch::Pins(Dispatcher, Vocabulary, &Modules, &|Module| {
			Table.Resolve(Module)
		})?;

	Table.Pins = Pins;

	Ok(Table)
}

/// Collect the `::`-joined module path of every `.rs` file under `Directory`.
fn Walk(Directory: &Path, Root: &Path, Out: &mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Walk(&Path, Root, Out);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(Root) else {
			continue;
		};

		let Stem = Relative.with_extension("");

		let Segments: Vec<String> = Stem
			.components()
			.filter_map(|Each| Each.as_os_str().to_str().map(str::to_string))
			.collect();

		if !Segments.is_empty() {
			Out.push(Segments.join("::"));
		}
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Handler::{
	Extract::{
		Read::Normalise::Fn as Normalise,
		Record::Wires::RecordWires as Wires,
	},
	Project::{Handler, Wire},
};
