//! # Implementation::Parse::Vocabulary: Read the Store vocabulary module tree into a module-path -> value map.
//!
//! ## Contract
//!
//! - `Fn`: Read the Store vocabulary module tree rooted at `Root` (the
//!   `Vocabulary.rs` module path or its companion `Vocabulary` directory) into a
//!   map of module path below the root joined with `::` to its `Const` string
//!   literal.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Parse`; the parent module owns the shared
//!   contract.

/// Read the Store vocabulary module tree rooted at `Root` into a module-path ->
/// value map.
///
/// # Errors
///
/// Returns a refusal naming the unreadable directory when the tree cannot be
/// listed.
pub fn Fn(Root: &Path) -> Result<BBTreeMap<String, String>, String> {
	let Directory =
		if Root.is_dir() { Root.to_path_buf() } else { Root.with_extension("") };

	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	Walk(&Directory, &Directory, &mut Out)?;

	Ok(Out)
}

/// Collect the `Const` string literal of every leaf below `At`.
fn Walk(
	Root: &Path,

	At: &Path,

	Out: &mut BBTreeMap<String, String>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(At).map_err(|Why| {
		format!("implementation: cannot read `{}`: {Why}", At.display())
	})?;

	let mut Paths: Vec<PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Walk(Root, &Path, Out)?;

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
			.filter_map(|Each| { Each.as_os_str().to_str().map(str::to_string) })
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

			Out.insert(Key.clone(), Text.value());
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
