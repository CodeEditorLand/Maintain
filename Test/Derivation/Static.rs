//! # Test::Derivation::Static: every Maintain derivation domain is catalogued
//!
//! ## Contract
//!
//! - `Every_Maintain_Domain_Is_Registered`: scans every authored Rust source
//!   under `Element/Maintain/Configuration/Source` for `impl ... Domain for`
//!   blocks (the shared `Hosted::Derivation::Domain` trait, imported directly
//!   or through a `DerivationDomain` / `Domain_Trait` alias), resolves each
//!   block's `const ID` (a string literal or a `&str` constant declared in the
//!   same file or in the module named by the last path segment), and requires
//!   the id to be present in `Derivation::Catalog::All()`.
//! - `Catalog_Is_Structurally_Valid`: `Catalog::Validate()` reports no findings
//!   and every row has a non-empty id, version and description.
//! - `MUST` fail when a new `impl Domain for` is added without a catalog row,
//!   or when its id cannot be resolved statically, so the check never silently
//!   skips a domain.
//!
//! ## Limits
//!
//! - Static source scan, not a macro-expanded compilation: a domain generated
//!   by a macro or declared outside `Element/Maintain/Configuration/Source`
//!   (for example `Store.Freeze.Platform` in `Substrate/Store`) is not seen
//!   here; the catalog may hold rows owned by other crates.
//! - Reads files only; never writes and never invokes a domain.
//!
//! Because: an unregistered domain is an orphan derivation; one static test
//! turns "remember to add a catalog row" into a failing check.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derivation::Catalog;

fn Source_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Configuration/Source")
}

fn Rust_Files(At:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(At) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Rust_Files(&Path, Out);
		} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
			Out.push(Path);
		}
	}
}

fn Relative(Root:&Path, At:&Path) -> String {
	At.strip_prefix(Root)
		.map(|Each| Each.to_string_lossy().replace('\\', "/"))
		.unwrap_or_else(|_| At.to_string_lossy().into_owned())
}

/// Collect every single-line `const NAME:&str = "literal"` declaration in
/// `Text`, keyed by `(module stem, NAME)`.
fn Collect_Consts(
	Stem:&str,
	Text:&str,
	Out:&mut BTreeMap<(String, String), String>,
) {
	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Rest = Trimmed.strip_prefix("pub ").unwrap_or(Trimmed);

		let Some(Rest) = Rest.strip_prefix("const ") else {
			continue;
		};

		let Some((Name, Value)) = Rest.split_once(':') else {
			continue;
		};

		let Some((Type, Init)) = Value.split_once('=') else {
			continue;
		};

		if !Type.contains("str") {
			continue;
		}

		let Literal = Init.trim().trim_end_matches(';').trim();

		let Some(Inner) =
			Literal.strip_prefix('"').and_then(|Each| Each.strip_suffix('"'))
		else {
			continue;
		};

		if Inner.contains('"') {
			continue;
		}

		Out.insert(
			(Stem.to_string(), Name.trim().to_string()),
			Inner.to_string(),
		);
	}
}

/// Resolve one `const ID` expression to its string value: a literal, a
/// same-file constant, or a module-path constant resolved against the
/// declaring file's own module directory (so same-named `Contract.rs`/
/// `Render.rs` modules in different domains never collide), falling back to
/// the stem-keyed table for legacy `crate::` paths.
fn Resolve_ID(
	Expr:&syn::Expr,
	Same_File:&BTreeMap<(String, String), String>,
	All:&BTreeMap<(String, String), String>,
	Dir:&str,
	By_Path:&BTreeMap<(String, String), String>,
) -> Option<String> {
	match Expr {
		syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Value), .. }) => {
			Some(Value.value())
		},

		syn::Expr::Group(Group) => {
			Resolve_ID(&Group.expr, Same_File, All, Dir, By_Path)
		},

		syn::Expr::Path(Path) => {
			let Segments:Vec<String> = Path
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			match Segments.as_slice() {
				[Name] => {
					Same_File
						.iter()
						.find(|((_, Key), _)| Key == Name)
						.map(|(_, Value)| Value.clone())
				},

				[.., Module, Name] => {
					let Module_Path:Vec<String> = Segments
						[..Segments.len() - 1]
						.iter()
						.filter(|Each| Each.as_str() != "crate")
						.cloned()
						.collect();

					let mut Base:Vec<String> =
						match Segments.first().map(String::as_str) {
							Some("super") => {
								let mut Parts:Vec<String> = Dir
									.split('/')
									.filter(|Each| !Each.is_empty())
									.map(str::to_string)
									.collect();

								Parts.pop();

								Parts
							},

							Some("self") => {
								Dir.split('/')
									.filter(|Each| !Each.is_empty())
									.map(str::to_string)
									.collect()
							},

							Some("crate") => Vec::new(),

							_ => {
								Dir.split('/')
									.filter(|Each| !Each.is_empty())
									.map(str::to_string)
									.collect()
							},
						};

					for Part in &Module_Path {
						if Part == "super" {
							Base.pop();
						} else if Part != "self" {
							Base.push(Part.clone());
						}
					}

					let Candidate = Base.join("/");

					By_Path.get(&(Candidate, Name.clone())).cloned().or_else(
						|| All.get(&(Module.clone(), Name.clone())).cloned(),
					)
				},

				_ => None,
			}
		},

		_ => None,
	}
}

#[test]
fn Every_Maintain_Domain_Is_Registered() {
	let Source = Source_Root();

	let mut Files:Vec<PathBuf> = Vec::new();

	Rust_Files(&Source, &mut Files);

	Files.sort();

	assert!(!Files.is_empty(), "no Rust sources under {}", Source.display());

	let mut Texts:Vec<(String, PathBuf, String)> = Vec::new();

	for File in &Files {
		let Text = std::fs::read_to_string(File)
			.unwrap_or_else(|Why| panic!("{}: {Why}", File.display()));

		let Stem = File
			.file_stem()
			.and_then(|Each| Each.to_str())
			.unwrap_or_default()
			.to_string();

		Texts.push((Stem, File.clone(), Text));
	}

	let mut All_Consts:BTreeMap<(String, String), String> = BTreeMap::new();

	for (Stem, _, Text) in &Texts {
		Collect_Consts(Stem, Text, &mut All_Consts);
	}

	// Path-keyed constants (relative module path without `.rs`, e.g.
	// `Ownership/Contract`) so `super::Contract::Domain_ID` resolves to the
	// owning module instead of whichever same-stem file sorted last.
	let mut By_Path:BTreeMap<(String, String), String> = BTreeMap::new();

	for (_, File, Text) in &Texts {
		let Key =
			Relative(&Source, File).trim_end_matches(".rs").replace('\\', "/");

		Collect_Consts(&Key, Text, &mut By_Path);
	}

	let Registered:BTreeSet<String> =
		Catalog::All().iter().map(|Each| Each.ID.to_string()).collect();

	let mut Found:Vec<(String, String)> = Vec::new();

	let mut Unresolved:Vec<String> = Vec::new();

	let mut Parse_Failures:Vec<String> = Vec::new();

	for (Stem, File, Text) in &Texts {
		if !Text.contains("Domain") || !Text.contains(" for ") {
			continue;
		}

		let Ast = match syn::parse_file(Text) {
			Ok(Ast) => Ast,

			Err(Why) => {
				Parse_Failures
					.push(format!("{}: {Why}", Relative(&Source, File)));

				continue;
			},
		};

		let mut Same_File:BTreeMap<(String, String), String> = BTreeMap::new();

		Collect_Consts(Stem, Text, &mut Same_File);

		let Dir = Relative(&Source, File)
			.trim_end_matches(".rs")
			.rsplit_once('/')
			.map(|(Parent, _)| Parent.to_string())
			.unwrap_or_default();

		for Item in &Ast.items {
			let syn::Item::Impl(Impl) = Item else {
				continue;
			};

			let Some(Trait) = &Impl.trait_ else {
				continue;
			};

			let Last = Trait
				.0
				.segments
				.last()
				.map(|Each| Each.ident.to_string())
				.unwrap_or_default();

			if !Last.contains("Domain") {
				continue;
			}

			let Has_ID = Impl.items.iter().any(
				|Each| matches!(Each, syn::ImplItem::Const(Const) if Const.ident == "ID"),
			);

			let Has_Version = Impl.items.iter().any(|Each| {
				matches!(Each, syn::ImplItem::Const(Const) if Const.ident == "VERSION")
			});

			let Has_Fingerprint = Impl.items.iter().any(|Each| {
				matches!(Each, syn::ImplItem::Fn(Fn) if Fn.sig.ident == "Fingerprint")
			});

			if !(Has_ID && Has_Version && Has_Fingerprint) {
				continue;
			}

			let Mut_ID = Impl.items.iter().find_map(|Each| {
				match Each {
					syn::ImplItem::Const(Const) if Const.ident == "ID" => {
						Some(&Const.expr)
					},

					_ => None,
				}
			});

			let Where = Relative(&Source, File);

			match Mut_ID.and_then(|Expr| {
				Resolve_ID(Expr, &Same_File, &All_Consts, &Dir, &By_Path)
			}) {
				Some(ID) => Found.push((ID, Where)),

				None => Unresolved.push(Where),
			}
		}
	}

	assert!(
		Parse_Failures.is_empty(),
		"cannot parse candidate derivation sources:\n{}",
		Parse_Failures.join("\n")
	);

	assert!(
		Unresolved.is_empty(),
		"cannot statically resolve `const ID` for these Domain impls; use a string literal or a `const NAME:&str = \"...\"` in the same module:\n{}",
		Unresolved.join("\n")
	);

	assert!(
		!Found.is_empty(),
		"static scanner found no Domain impls under {}",
		Source.display()
	);

	let Missing:Vec<String> = Found
		.iter()
		.filter(|(ID, _)| !Registered.contains(ID))
		.map(|(ID, Where)| format!("{ID}  ({Where})"))
		.collect();

	assert!(
		Missing.is_empty(),
		"Domain impl(s) missing from Derivation::Catalog::All(); register a catalog row (and its gate/validator path):\n{}\nregistered: {}",
		Missing.join("\n"),
		Registered.into_iter().collect::<Vec<_>>().join(", ")
	);
}

#[test]
fn Catalog_Is_Structurally_Valid() {
	let Entries = Catalog::All();

	assert!(!Entries.is_empty(), "catalog is empty");

	let Findings = Catalog::Validate();

	assert!(Findings.is_empty(), "catalog findings: {Findings:?}");

	for Entry in &Entries {
		assert!(!Entry.ID.is_empty(), "catalog row with empty id");

		assert!(
			!Entry.Version.is_empty(),
			"catalog row {} has an empty version",
			Entry.ID
		);

		assert!(
			!Entry.Description.is_empty(),
			"catalog row {} has an empty description",
			Entry.ID
		);
	}
}
