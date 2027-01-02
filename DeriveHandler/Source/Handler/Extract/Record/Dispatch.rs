//! # DeriveHandler::Handler::Extract::Record::Dispatch: derived ARRT module pins from the Mountain dispatcher
//!
//! ## Contract
//!
//! - `Dispatcher`: repository-relative path of the Mountain
//!   `MountainIPCInvoke.rs` `Compositional::Trigger!` dispatcher that owns
//!   every IPC wire arm.
//! - `Pins(Dispatcher, Vocabulary, Modules, Resolve) ->
//!   Result<BBTreeMap<String, String>, String>`: derives the ARRT module-path
//!   to wire pin map from source facts: the dispatcher `use` imports map
//!   handler aliases to handler-tree module paths (absolute
//!   `crate::IPC::WindServiceHandlers::...` imports and relative imports rooted
//!   at a glob-imported handler module), and each `Trigger!` arm maps its exact
//!   wire string(s) (literals and `Store::Foundation::Vocabulary::IPC`
//!   constants) to the handler module its body calls.
//! - Refuses an ambiguous module (two different wires for one module) and a
//!   dispatched module with no exact wire that no vocabulary/channel match
//!   resolves (mechanism: `Result<_, String>`).
//! - A module exporting `Fn`/`Route` that is neither pinned nor vocabulary/
//!   channel resolvable is a derived helper leaf (the collector skips it); no
//!   hand-maintained skip or override list exists.
//!
//! ## Limits
//!
//! - Reads only top-level `Trigger!` arms and the first dispatched handler call
//!   in each arm body; a handler dispatched only from a nested closure or a
//!   non-`Trigger!` router is resolved through the vocabulary/channel table or
//!   remains a helper.
//! - Source token parsing only; it never compiles or executes Mountain code.

/// Repository-relative path of the Mountain IPC dispatcher source.
pub const Dispatcher: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs";

/// Derive the ARRT module-path to wire pins from the Mountain dispatcher.
///
/// # Errors
///
/// Returns a message when the dispatcher source does not parse, a module is
/// pinned to two different wires, or a dispatched module has no exact wire and
/// no vocabulary/channel match.
pub fn Pins(
	Dispatcher_: &str,

	Vocabulary: &Path,

	Modules: &[String],

	Resolve: &dyn Fn(&str) -> Option<String>,
) -> Result<BBTreeMap<String, String>, String> {
	let Vocabulary_Map =
		super::WireTable::Vocabulary(Vocabulary).unwrap_or_default();

	let File = syn::parse_file(Dispatcher_)
		.map_err(|Why| format!("dispatcher parse: {Why}"))?;

	let (Aliases, Globs) = Imports(&File, Modules);

	let Stream: proc_macro2::TokenStream = Dispatcher_
		.parse()
		.map_err(|Why| format!("dispatcher tokens: {Why}"))?;

	let mut Triggers: Vec<proc_macro2::Group> = Vec::new();

	Find_Triggers(Stream, &mut Triggers);

	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for Trigger in Triggers {
		let Tokens: Vec<proc_macro2::TokenTree> =
			Trigger.stream().into_iter().collect();

		let Some(Rows) = Rows_Group(&Tokens) else {
			continue;
		};

		let mut Raw_Arms: Vec<Vec<proc_macro2::TokenTree>> = Vec::new();

		let mut Current: Vec<proc_macro2::TokenTree> = Vec::new();

		for Token in Rows.stream() {
			if let proc_macro2::TokenTree::Punct(Punct) = &Token {
				if Punct.as_char() == ',' {
					if !Current.is_empty() {
						Raw_Arms.push(std::mem::take(&mut Current));
					}

					continue;
				}
			}

			Current.push(Token);
		}

		if !Current.is_empty() {
			Raw_Arms.push(Current);
		}

		for Raw in Raw_Arms {
			let Some(Arrow) = Arrow_Index(&Raw) else {
				continue;
			};

			let Left = &Raw[..Arrow];

			let Right = &Raw[Arrow + 2..];

			let Wires = Pattern_Wires(Left, &Vocabulary_Map);

			let Some(Module) = Arm_Module(Right, &Aliases, &Globs, Modules)
			else {
				continue;
			};

			if Wires.is_empty() {
				if Resolve(&Module).is_none() {
					return Err(format!(
						"dispatcher arm for module `{Module}` has no exact wire"
					));
				}

				continue;
			}

			for Wire in Wires {
				if let Some(Existing) = Out.get(&Module) {
					if *Existing != Wire {
						return Err(format!(
							"dispatcher module `{Module}` is pinned to two wires: `{Existing}` and `{Wire}`"
						));
					}

					continue;
				}

				Out.insert(Module.clone(), Wire);
			}
		}
	}

	Ok(Out)
}

/// The module-path key of a `Store::Foundation::Vocabulary::<Path>::Const`
/// token run starting at `Index` when `Tokens[Index]` is `Vocabulary`.
fn Vocabulary_Key(
	Tokens: &[proc_macro2::TokenTree],

	Index: usize,
) -> Option<String> {
	if !matches!(&Tokens[Index], proc_macro2::TokenTree::Ident(Each) if Each == "Vocabulary")
	{
		return None;
	}

	let mut Segments: Vec<String> = Vec::new();

	let mut At = Index + 1;

	while At + 2 < Tokens.len() {
		let First = matches!(&Tokens[At], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

		let Second = matches!(&Tokens[At + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

		if !(First && Second) {
			break;
		}

		let proc_macro2::TokenTree::Ident(Each) = &Tokens[At + 2] else {
			break;
		};

		Segments.push(Each.to_string());

		At += 3;
	}

	if Segments.last().map(String::as_str) != Some("Const") {
		return None;
	}

	Segments.pop();

	if Segments.is_empty() {
		return None;
	}

	Some(Segments.join("::"))
}

/// Flatten every `use` item into `(path segments, local alias)` pairs and the
/// handler-tree glob parents, resolving handler aliases to module paths.
fn Imports(
	File: &syn::File,

	Modules: &[String],
) -> (BBTreeMap<String, String>, Vec<String>) {
	let mut Paths: Vec<(Vec<String>, String)> = Vec::new();

	let mut Globs: Vec<String> = Vec::new();

	for Item in &File.items {
		if let syn::Item::Use(Use) = Item {
			Flatten(&Use.tree, &mut Vec::new(), &mut Paths, &mut Globs);
		}
	}

	let mut Aliases: BBTreeMap<String, String> = BBTreeMap::new();

	for (Path, Alias) in Paths {
		let Module = if Path.len() >= 5
			&& Path[0] == "crate"
			&& Path[1] == "IPC"
			&& Path[2] == "WindServiceHandlers"
		{
			let Rest = &Path[3..];

			if Rest.len() < 2 || !Is_Export(Rest[Rest.len() - 1].as_str()) {
				continue;
			}

			Rest[..Rest.len() - 1].join("::")
		} else if Path.len() >= 3 && Is_Export(Path[Path.len() - 1].as_str()) {
			let Root = &Path[0];

			let mut Matches: Vec<&String> = Globs
				.iter()
				.filter(|Parent| {
					let Prefix = format!("{Parent}::{Root}");

					Modules.iter().any(|Each| {
						Each == &Prefix
							|| Each.starts_with(&format!("{Prefix}::"))
					})
				})
				.collect();

			Matches.sort();

			Matches.dedup();

			let Some(Parent) = Matches.first() else {
				continue;
			};

			if Matches.len() != 1 {
				continue;
			}

			let Rest = &Path[1..Path.len() - 1];

			let mut Segments: Vec<String> = vec![Parent.to_string()];

			Segments.extend(Rest.iter().cloned());

			Segments.join("::")
		} else {
			continue;
		};

		if Modules.iter().any(|Each| *Each == Module) {
			Aliases.insert(Alias, Module);
		}
	}

	(Aliases, Globs)
}

/// Flatten one `use` tree into leaf paths and glob parents.
fn Flatten(
	Tree: &syn::UseTree,

	Prefix: &mut Vec<String>,

	Paths: &mut Vec<(Vec<String>, String)>,

	Globs: &mut Vec<String>,
) {
	match Tree {
		syn::UseTree::Path(Path) => {
			Prefix.push(Path.ident.to_string());

			Flatten(&Path.tree, Prefix, Paths, Globs);

			Prefix.pop();
		},

		syn::UseTree::Name(Name) => {
			let mut Full = Prefix.clone();

			Full.push(Name.ident.to_string());

			Paths.push((Full, Name.ident.to_string()));
		},

		syn::UseTree::Rename(Rename) => {
			let mut Full = Prefix.clone();

			Full.push(Rename.ident.to_string());

			Paths.push((Full, Rename.rename.to_string()));
		},

		syn::UseTree::Glob(_) => {
			if Prefix.len() == 4
				&& Prefix[0] == "crate"
				&& Prefix[1] == "IPC"
				&& Prefix[2] == "WindServiceHandlers"
			{
				Globs.push(Prefix[3].clone());
			}
		},

		syn::UseTree::Group(Group) => {
			for Item in &Group.items {
				Flatten(Item, Prefix, Paths, Globs);
			}
		},
	}
}

/// Whether `Name` is an ARRT handler export function name.
fn Is_Export(Name: &str) -> bool { matches!(Name, "Fn" | "Route" | "route") }

/// Collect every `Compositional::Trigger!` group in the token stream.
fn Find_Triggers(
	Tokens: proc_macro2::TokenStream,

	Out: &mut Vec<proc_macro2::Group>,
) {
	let List: Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0usize;

	while Index < List.len() {
		if let proc_macro2::TokenTree::Ident(Ident) = &List[Index] {
			if Ident == "Compositional" && Index + 5 < List.len() {
				let Colon_1 = matches!(&List[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

				let Colon_2 = matches!(&List[Index + 2], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

				let Trigger = matches!(&List[Index + 3], proc_macro2::TokenTree::Ident(Each) if Each == "Trigger");

				let Bang = matches!(&List[Index + 4], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '!');

				if Colon_1 && Colon_2 && Trigger && Bang {
					if let proc_macro2::TokenTree::Group(Group) =
						&List[Index + 5]
					{
						if Group.delimiter() == proc_macro2::Delimiter::Brace {
							Out.push(Group.clone());

							Index += 6;

							continue;
						}
					}
				}
			}
		}

		if let proc_macro2::TokenTree::Group(Group) = &List[Index] {
			Find_Triggers(Group.stream(), Out);
		}

		Index += 1;
	}
}

/// The `Rows: { ... }` group of one `Trigger!` invocation.
fn Rows_Group(Tokens: &[proc_macro2::TokenTree]) -> Option<proc_macro2::Group> {
	for Index in 0..Tokens.len() {
		if let proc_macro2::TokenTree::Ident(Ident) = &Tokens[Index] {
			if Ident == "Rows" && Index + 2 < Tokens.len() {
				let Colon = matches!(&Tokens[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

				if Colon {
					if let proc_macro2::TokenTree::Group(Group) =
						&Tokens[Index + 2]
					{
						if Group.delimiter() == proc_macro2::Delimiter::Brace {
							return Some(Group.clone());
						}
					}
				}
			}
		}
	}

	None
}

/// The `=>` arrow position in one raw arm token list.
fn Arrow_Index(Tokens: &[proc_macro2::TokenTree]) -> Option<usize> {
	for Index in 0..Tokens.len().saturating_sub(1) {
		let Equal = matches!(&Tokens[Index], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '=');

		let Greater = matches!(&Tokens[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '>');

		if Equal && Greater {
			return Some(Index);
		}
	}

	None
}

/// Exact wire strings named by one match-arm pattern (literals and vocabulary
/// constant identifiers).
fn Pattern_Wires(
	Tokens: &[proc_macro2::TokenTree],

	Vocabulary: &BBTreeMap<String, String>,
) -> Vec<String> {
	let mut Wires: Vec<String> = Vec::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		match &Tokens[Index] {
			proc_macro2::TokenTree::Ident(Ident) => {
				if Ident == "if" {
					break;
				}

				if let Some(Key) = Vocabulary_Key(Tokens, Index) {
					if let Some(Wire) = Vocabulary.get(&Key) {
						if !Wires.contains(Wire) {
							Wires.push(Wire.clone());
						}
					}
				}
			},

			proc_macro2::TokenTree::Literal(Literal) => {
				let Text = Literal.to_string();

				if let Ok(Value) = syn::parse_str::<syn::LitStr>(&Text) {
					let Wire = Value.value();

					if !Wires.contains(&Wire) {
						Wires.push(Wire);
					}
				}
			},

			_ => {},
		}

		Index += 1;
	}

	Wires
}

/// Resolve the handler module a dispatch arm body calls, if any.
fn Arm_Module(
	Tokens: &[proc_macro2::TokenTree],

	Aliases: &BBTreeMap<String, String>,

	Globs: &[String],

	Modules: &[String],
) -> Option<String> {
	if Tokens.is_empty() {
		return None;
	}

	if let proc_macro2::TokenTree::Group(Group) = &Tokens[0] {
		if Group.delimiter() == proc_macro2::Delimiter::Brace {
			let Inner: Vec<proc_macro2::TokenTree> =
				Group.stream().into_iter().collect();

			return Arm_Module(&Inner, Aliases, Globs, Modules);
		}
	}

	if let proc_macro2::TokenTree::Ident(Ident) = &Tokens[0] {
		let Name = Ident.to_string();

		if matches!(
			Name.as_str(),
			"let" | "if" | "match" | "for" | "while" | "loop" | "return"
		) {
			return None;
		}

		if Name == "call" && Tokens.len() > 2 {
			let Bang = matches!(&Tokens[1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '!');

			if Bang {
				if let proc_macro2::TokenTree::Group(Group) = &Tokens[2] {
					for Token in Group.stream() {
						if let proc_macro2::TokenTree::Ident(Each) = Token {
							if let Some(Module) = Aliases.get(&Each.to_string())
							{
								return Some(Module.clone());
							}
						}
					}
				}
			}

			return None;
		}

		if let Some(Module) = Aliases.get(&Name) {
			return Some(Module.clone());
		}

		let Segments = Path_Segments(Tokens);

		if Segments.is_empty() {
			return None;
		}

		let Joined = Segments.join("::");

		if Modules.iter().any(|Each| *Each == Joined) {
			return Some(Joined);
		}

		if Segments.len() >= 2 {
			let Head = Segments[..Segments.len() - 1].join("::");

			if Modules.iter().any(|Each| *Each == Head) {
				return Some(Head);
			}

			let Suffix = format!("::{Head}");

			let mut Matches: Vec<&String> = Modules
				.iter()
				.filter(|Each| Each.ends_with(&Suffix) || **Each == Head)
				.collect();

			Matches.sort();

			Matches.dedup();

			if Matches.len() == 1 {
				return Some(Matches[0].clone());
			}
		}

		let First = &Segments[0];

		let mut Matches: Vec<&String> = Modules
			.iter()
			.filter(|Each| {
				*Each == First || Each.ends_with(&format!("::{First}"))
			})
			.collect();

		Matches.sort();

		Matches.dedup();

		if Matches.len() == 1 {
			return Some(Matches[0].clone());
		}

		let _ = Globs;
	}

	None
}

/// Leading `::`-separated identifier segments of a call path.
fn Path_Segments(Tokens: &[proc_macro2::TokenTree]) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		match &Tokens[Index] {
			proc_macro2::TokenTree::Ident(Ident) => {
				Out.push(Ident.to_string());
			},

			proc_macro2::TokenTree::Punct(Punct) if Punct.as_char() == ':' => {
			},

			_ => break,
		}

		Index += 1;
	}

	Out
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
