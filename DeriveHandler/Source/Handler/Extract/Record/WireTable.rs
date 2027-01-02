//! # DeriveHandler::Handler::Extract::Record::WireTable: read the vocabulary constant names and the channel variant names into a wire table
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
/// The vocabulary module tree at `Vocabulary_Path` is walked and every `IPC`
/// leaf's `pub const Const` string literal is taken, keyed by its module path
/// below `IPC`; the channel source is read through
/// `DeriveChannel::Channel::Extract` so the `Variant => "wire"` table keeps one
/// owner. An unreadable or unparseable tree yields an empty table rather than
/// an error; `Derived` adds the dispatcher-derived pins and `Join` treats an
/// ARRT module that is neither pinned nor resolvable as a derived helper leaf.
pub fn Fn(Vocabulary_Path: &Path, Channel: &str) -> Wires {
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

	if let Ok(Entries) = Vocabulary(Vocabulary_Path) {
		for (Key, Wire) in Entries {
			if let Some(Name) = Key.strip_prefix("IPC::") {
				Add(Name, &Wire);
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
	Vocabulary_Path: &Path,

	Channel: &str,

	Dispatcher: &str,

	Handler_Root: &Path,
) -> Result<Wires, String> {
	let mut Table = Fn(Vocabulary_Path, Channel);

	let mut Modules: Vec<String> = Vec::new();

	Walk(Handler_Root, Handler_Root, &mut Modules);

	Modules.sort();

	Modules.dedup();

	let Pins = super::Dispatch::Pins(
		Dispatcher,
		Vocabulary_Path,
		&Modules,
		&|Module| Table.Resolve(Module),
	)?;

	Table.Pins = Pins;

	Ok(Table)
}

/// Read the Store vocabulary module tree rooted at `Root` (the `Vocabulary.rs`
/// module path or its companion `Vocabulary` directory) into a map of module
/// path below the root joined with `::` to its `Const` string literal; leaf
/// files are one nameless `Const` per `Vocabulary/<Module>/<Leaf>.rs` or
/// `Vocabulary/IPC/<Category>/<Leaf>.rs`.
///
/// # Errors
///
/// Returns a message naming the unreadable directory when the tree cannot be
/// listed.
pub fn Vocabulary(Root: &Path) -> Result<BBTreeMap<String, String>, String> {
	let Directory = if Root.is_dir() {
		Root.to_path_buf()
	} else {
		Root.with_extension("")
	};

	let mut Map: BBTreeMap<String, String> = BBTreeMap::new();

	Walk_Vocabulary(&Directory, &Directory, &mut Map)?;

	Ok(Map)
}

/// Collect the `Const` string literal of every leaf below `At`.
fn Walk_Vocabulary(
	Root: &Path,

	At: &Path,

	Map: &mut BBTreeMap<String, String>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(At)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	let mut Paths: Vec<PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Walk_Vocabulary(Root, &Path, Map)?;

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

		if Segments.len() < 2 {
			continue;
		}

		let Ok(Source) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Ok(File) = syn::parse_file(&Source) else {
			continue;
		};

		let Key = Segments.join("::");

		for Item in &File.items {
			let syn::Item::Const(Constant) = Item else {
				continue;
			};

			let syn::Expr::Lit(Literal) = &*Constant.expr else {
				continue;
			};

			let syn::Lit::Str(Text) = &Literal.lit else {
				continue;
			};

			Map.insert(Key.clone(), Text.value());
		}
	}

	Ok(())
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

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Handler::{
	Extract::{
		Read::Normalise::Fn as Normalise,
		Record::Wires::RecordWires as Wires,
	},
	Project::{Handler, Wire},
};
