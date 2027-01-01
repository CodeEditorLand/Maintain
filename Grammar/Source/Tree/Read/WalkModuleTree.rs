//! # Grammar::Tree::Read::WalkModuleTree: derive the module tree from the `.rs` files
//!
//! ## Contract
//!
//! - `Fn(Directory:&Path, Relative:&str, Family:&str, Node:&mut TreeDirectory,
//!   Implemented:&mut Vec<String>, Watches:&mut Vec<String>) ->
//!   syn::Result<()>`: recursively derive `Node` from the `.rs` files under
//!   `Directory`, recording each implemented surface id and each absolute file
//!   watch. A directory with a same-named `.rs` sibling is that file's
//!   child-module directory (`Foo.rs` + `Foo/`), so the file owns the
//!   module/surface and the directory is not scanned as a module or surface
//!   source.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Read`; the parent module owns the shared
//!   contract.

/// Recursively derive `Node` from the `.rs` files under `Directory`, recording
/// each implemented surface id and each absolute file watch.
pub(crate) fn Fn(
	Directory:&std::path::Path,

	Relative:&str,

	Family:&str,

	Node:&mut TreeDirectory,

	Implemented:&mut Vec<String>,

	Watches:&mut Vec<String>,
) -> syn::Result<()> {

	let Entries = match std::fs::read_dir(Directory) {
		Ok(Each) => Each,

		Err(Why) => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),

				format!("cannot read {}: {Why}", Directory.display()),
			));
		},
	};

	let mut Paths:Vec<std::path::PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		let Name = match Path.file_name().and_then(|Each| Each.to_str()) {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		if Path.is_dir() {
			// A directory with a same-named `.rs` sibling is the child-module
			// directory of that file (Rust's `Foo.rs` + `Foo/` form). The file
			// owns the module and surface; Rust resolves the directory's leaves
			// through the file's `mod` declarations, so do not derive a second
			// module or surface from the directory.
			if Directory.join(format!("{Name}.rs")).is_file() {
				continue;
			}

			let Segment = Name.strip_prefix('$').unwrap_or(&Name);

			if !crate::Tree::Read::IsIdentifier::Fn(Segment) {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),

					format!(
						"ModuleTree: directory `{}` is not a Rust identifier",

						Path.display()
					),
				));
			}

			let Child_Relative = match Relative.is_empty() {
				true => Name.clone(),

				false => format!("{Relative}/{Name}"),
			};

			let mut Child = TreeDirectory::New();

			crate::Tree::Read::WalkModuleTree::Fn(
				&Path,

				&Child_Relative,

				Family,

				&mut Child,

				Implemented,

				Watches,
			)?;

			if !Child.Directories.is_empty() || !Child.Leaves.is_empty() {
				Node.Directories.insert(Segment.to_string(), Child);
			}

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Stem = match Path.file_stem().and_then(|Each| Each.to_str()) {
			Some(Each) => Each,

			None => continue,
		};

		let Module = Stem.strip_prefix('$').unwrap_or(Stem);

		if !crate::Tree::Read::IsIdentifier::Fn(Module) {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),

				format!(
					"ModuleTree: file `{}` has no valid Rust module name",

					Path.display()
				),
			));
		}

		let Relative_File = match Relative.is_empty() {
			true => Name.clone(),

			false => format!("{Relative}/{Name}"),
		};

		let Surface_Path =
			Relative_File.strip_suffix(".rs").unwrap_or(&Relative_File);

		Implemented.push(match Family.is_empty() {
			true => Surface_Path.to_string(),

			false => format!("{Family}/{Surface_Path}"),
		});

		Node.Leaves.push((Module.to_string(), Name));

		Watches.push(Path.to_string_lossy().to_string());
	}

	Ok(())
}

use crate::Tree::Contract::TreeDirectory::ContractTreeDirectory as TreeDirectory;
