//! # Query::Demand::Session::Imported: resolve the class imports of one pinned module
//!
//! ## Contract
//!
//! - `Imported(&self, Locator, Text) -> Result<Vec<Dependency>, String>`:
//!   returns the imported modules of `Locator`, dependencies first, each
//!   carrying the exported class or enum names the importer names, directly or
//!   through a re-export chain.
//! - `MUST` read every imported blob at the pinned revision through
//!   `Session::Read`, so the closure is pinned exactly like the primary module.
//! - `MUST` include only imports whose target actually declares or re-exports
//!   an exported class or enum of that name; an imported interface, constant or
//!   function names no projectable type and is skipped.
//! - `MUST` follow a relative or bare specifier only to a pinned blob that
//!   exists under `src/` (`Evaluation::Locate::Specifier`); a bare specifier is
//!   tried as a repository-root-relative path below `src/` and skipped when no
//!   such pinned blob exists, so an external npm package is never guessed.
//! - `MUST` resolve a default import to the named class or enum the target
//!   exports as default (`export default class Name`, a local declaration with
//!   `export default Name`, or a `default` re-export), and a namespace import
//!   to the exported members the importer actually reads through the namespace
//!   (`ns.Member` in a value or type position).
//! - `MUST` follow named and star re-exports to the module that declares the
//!   type, refusing an alias that renames the declared type because the
//!   projection kernel selects a type by its declared name.
//! - Refuses a module that does not parse and a closure larger than 64 modules.
//!
//! ## Limits
//!
//! - A namespace binding that is only passed around as a value, never read
//!   through `ns.Member`, names no projectable type and contributes nothing.
//! - An alias (`import { A as B }`, `export { A as B }`) is resolved by its
//!   exported/declared name `A`; a consumer that spells the local alias `B` is
//!   not renamed by the projection kernel.
//! - Cycles are broken at the first active module for ordering; names imported
//!   over a back-edge are still merged into the active module's dependency, so
//!   a type reachable only through the cycle is carried when the demanded type
//!   names it.
//! - The closure is resolved outside the tracked Salsa function and interned
//!   with the source; the tracked lowering itself performs no Git I/O.

impl super::Struct {
	/// Resolve the class imports of one pinned module, dependencies first.
	///
	/// # Errors
	///
	/// Returns an error when a module does not parse or the closure exceeds
	/// its module budget.
	pub(super) fn Imported(
		&self,

		Locator:&str,

		Text:&str,
	) -> Result<Vec<Dependency>, String> {
		let mut Ordered:Vec<Dependency> = Vec::new();

		let mut Active:Vec<String> = Vec::new();

		let mut Wanted:Vec<(String, Vec<String>)> = Vec::new();

		let Modules = self.Modules(Locator, Text)?;

		self.Visit(Modules, &mut Active, &mut Wanted, &mut Ordered)?;

		Ok(Ordered)
	}

	/// The class modules one module imports, grouped by target locator.
	fn Modules(
		&self,

		Locator:&str,

		Text:&str,
	) -> Result<Vec<(String, String, Vec<String>)>, String> {
		let Bindings =
			crate::Derive::Editor::Extract::Import::ReadBindings::Fn(
				Text, Locator,
			)
			.map_err(|Errors| {
				format!("{Locator} did not parse: {}", Errors.join("; "))
			})?;

		let mut Out:Vec<(String, String, Vec<String>)> = Vec::new();

		for Each in Bindings {
			// A named import asks for its imported name, a default import for
			// the target's default export, and a namespace import for each
			// member the importer actually reads through the binding.
			let Requested:Vec<(String, bool)> = match Each.Kind {
				Kind::Named => vec![(Each.Name.clone(), false)],

				Kind::Default => vec![(Each.Name.clone(), true)],

				Kind::Namespace => {
					let Members =
						crate::Derive::Editor::Extract::Import::Usage::Fn(
							Text, Locator, &Each.Name,
						)
						.map_err(|Errors| {
							format!(
								"{Locator} did not parse: {}",
								Errors.join("; ")
							)
						})?;

					Members.into_iter().map(|Member| (Member, false)).collect()
				},
			};

			for (Name, IsDefault) in Requested {
				let Candidates =
					crate::Query::Demand::Evaluation::Locate::Specifier(
						Locator, &Each.From,
					);

				for Candidate in Candidates {
					let Declared = match self.Read(&Candidate) {
						Ok(It) => It,

						Err(_) => continue,
					};

					let mut Visiting:Vec<String> = Vec::new();

					let Resolved = match IsDefault {
						true => {
							self.Default(&Candidate, &Declared, &mut Visiting)?
						},

						false => {
							self.Resolve(
								&Candidate,
								&Declared,
								&Name,
								&mut Visiting,
							)?
						},
					};

					let (Path, Text, ResolvedName) = match Resolved {
						Some(It) => It,

						None => continue,
					};

					match Out
						.iter()
						.position(|Each| Each.0.as_str() == Path.as_str())
					{
						Some(Index) => {
							if !Out[Index].2.contains(&ResolvedName) {
								Out[Index].2.push(ResolvedName);
							}
						},

						None => Out.push((Path, Text, vec![ResolvedName])),
					}

					break;
				}
			}
		}

		Ok(Out)
	}

	/// Resolve one named export of a pinned module to the module and declared
	/// class or enum name that define it.
	fn Resolve(
		&self,

		Locator:&str,

		Text:&str,

		Name:&str,

		Visiting:&mut Vec<String>,
	) -> Result<Option<(String, String, String)>, String> {
		let Key = format!("{Locator}#{Name}");

		if Visiting.iter().any(|Each| Each == &Key) {
			return Ok(None);
		}

		Visiting.push(Key);

		let Outcome = self.ResolveInner(Locator, Text, Name, Visiting);

		Visiting.pop();

		Outcome
	}

	/// Resolve one named export without the cycle guard of `Resolve`.
	fn ResolveInner(
		&self,

		Locator:&str,

		Text:&str,

		Name:&str,

		Visiting:&mut Vec<String>,
	) -> Result<Option<(String, String, String)>, String> {
		let Exports = crate::Derive::Editor::Extract::Import::ReadExports::Fn(
			Text, Locator,
		)
		.map_err(|Errors| {
			format!("{Locator} did not parse: {}", Errors.join("; "))
		})?;

		if Exports.Class.iter().any(|Each| Each.as_str() == Name) {
			return Ok(Some((
				Locator.to_string(),
				Text.to_string(),
				Name.to_string(),
			)));
		}

		for Each in &Exports.Named {
			if Each.Exported != Name {
				continue;
			}

			// A local alias renames a type the projection kernel selects by
			// its declared name; only a same-name local export is usable.
			if Each.Local != Each.Exported {
				continue;
			}

			if let Some(From) = &Each.From {
				let Found =
					self.Follow(Locator, From, &Each.Local, false, Visiting)?;

				if Found.is_some() {
					return Ok(Found);
				}
			}
		}

		for From in &Exports.All {
			let Found = self.Follow(Locator, From, Name, false, Visiting)?;

			if Found.is_some() {
				return Ok(Found);
			}
		}

		Ok(None)
	}

	/// Resolve the default export of a pinned module to the module and declared
	/// class or enum name that define it.
	fn Default(
		&self,

		Locator:&str,

		Text:&str,

		Visiting:&mut Vec<String>,
	) -> Result<Option<(String, String, String)>, String> {
		let Key = format!("{Locator}#default");

		if Visiting.iter().any(|Each| Each == &Key) {
			return Ok(None);
		}

		Visiting.push(Key);

		let Outcome = self.DefaultInner(Locator, Text, Visiting);

		Visiting.pop();

		Outcome
	}

	/// Resolve the default export without the cycle guard of `Default`.
	fn DefaultInner(
		&self,

		Locator:&str,

		Text:&str,

		Visiting:&mut Vec<String>,
	) -> Result<Option<(String, String, String)>, String> {
		let Exports = crate::Derive::Editor::Extract::Import::ReadExports::Fn(
			Text, Locator,
		)
		.map_err(|Errors| {
			format!("{Locator} did not parse: {}", Errors.join("; "))
		})?;

		if let Some(Name) = &Exports.Default {
			return Ok(Some((
				Locator.to_string(),
				Text.to_string(),
				Name.clone(),
			)));
		}

		for Each in &Exports.Named {
			if Each.Exported != "default" {
				continue;
			}

			if let Some(From) = &Each.From {
				let Found = match Each.Local.as_str() {
					"default" => {
						self.Follow(Locator, From, "", true, Visiting)?
					},

					Local => {
						self.Follow(Locator, From, Local, false, Visiting)?
					},
				};

				if Found.is_some() {
					return Ok(Found);
				}
			}
		}

		Ok(None)
	}

	/// Follow one re-export specifier from `Locator` to the first pinned
	/// candidate that defines `Name`, or whose default export does when
	/// `IsDefault` is true.
	fn Follow(
		&self,

		Locator:&str,

		From:&str,

		Name:&str,

		IsDefault:bool,

		Visiting:&mut Vec<String>,
	) -> Result<Option<(String, String, String)>, String> {
		for Candidate in
			crate::Query::Demand::Evaluation::Locate::Specifier(Locator, From)
		{
			let Declared = match self.Read(&Candidate) {
				Ok(It) => It,

				Err(_) => continue,
			};

			let Found = match IsDefault {
				true => self.Default(&Candidate, &Declared, Visiting)?,

				false => self.Resolve(&Candidate, &Declared, Name, Visiting)?,
			};

			if Found.is_some() {
				return Ok(Found);
			}
		}

		Ok(None)
	}

	/// Visit imported modules depth-first so dependencies precede importers.
	fn Visit(
		&self,

		Modules:Vec<(String, String, Vec<String>)>,

		Active:&mut Vec<String>,

		Wanted:&mut Vec<(String, Vec<String>)>,

		Ordered:&mut Vec<Dependency>,
	) -> Result<(), String> {
		for (Path, Text, Names) in Modules {
			// Remember every name any importer takes from `Path`, including a
			// back-edge to a module already on the active stack: that module's
			// active frame adds its dependency only after its children return,
			// so without this a type reachable only through the cycle would
			// stay out of its dependency names.
			match Wanted
				.iter_mut()
				.find(|Each| Each.0.as_str() == Path.as_str())
			{
				Some(Existing) => {
					for Name in &Names {
						if !Existing.1.contains(Name) {
							Existing.1.push(Name.clone());
						}
					}
				},

				None => {
					Wanted.push((Path.clone(), Names.clone()));
				},
			}

			if Active.contains(&Path) {
				continue;
			}

			Active.push(Path.clone());

			let Children = self.Modules(&Path, &Text)?;

			self.Visit(Children, Active, Wanted, Ordered)?;

			Active.pop();

			let Accumulated = Wanted
				.iter()
				.find(|Each| Each.0.as_str() == Path.as_str())
				.map(|Each| Each.1.clone())
				.unwrap_or(Names);

			match Ordered
				.iter_mut()
				.find(|Each| Each.Path.as_str() == Path.as_str())
			{
				Some(Existing) => {
					for Name in Accumulated {
						if !Existing.Names.contains(&Name) {
							Existing.Names.push(Name);
						}
					}
				},

				None => {
					match Ordered.len() >= 64 {
						true => {
							return Err(format!(
								"import closure exceeds 64 modules at `{Path}`"
							));
						},

						false => {},
					}

					Ordered.push(Dependency { Names:Accumulated, Path, Text });
				},
			}
		}

		Ok(())
	}
}

use crate::{
	Derive::Editor::Extract::Import::Kind::Enum as Kind,
	Query::Demand::Evaluation::Dependency::Struct as Dependency,
};

#[cfg(test)]
mod Tests {
	use std::{
		fs,
		path::{Path, PathBuf},
	};

	use super::*;

	/// A unique scratch repository removed on drop.
	struct Temp {
		Root:PathBuf,
	}

	impl Temp {
		/// Create an empty scratch root for one test.
		fn New(Name:&str) -> Self {
			let Root = std::env::temp_dir().join(format!(
				"land-query-imported-test-{}-{Name}",
				std::process::id()
			));

			let _ = fs::remove_dir_all(&Root);

			fs::create_dir_all(Root.join("src")).expect("mkdir");

			Self { Root }
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = fs::remove_dir_all(&self.Root); }
	}

	/// Write the fixture files and commit them as the pinned revision.
	fn Commit(Root:&Path, Files:&[(&str, &str)]) -> String {
		let Handle = git2::Repository::init(Root).expect("init");

		{
			let mut Config = Handle.config().expect("config");

			Config.set_str("user.name", "Test").expect("name");

			Config.set_str("user.email", "test@example.com").expect("email");
		}

		for (File, Body) in Files {
			let Path = Root.join(File);

			if let Some(Parent) = Path.parent() {
				fs::create_dir_all(Parent).expect("mkdir");
			}

			fs::write(&Path, *Body).expect("write");
		}

		{
			let mut Index = Handle.index().expect("index");

			for (File, _) in Files {
				Index.add_path(Path::new(*File)).expect("add");
			}

			Index.write().expect("write index");
		}

		let Tree = Handle.index().expect("index").write_tree().expect("tree");

		let Object = Handle.find_tree(Tree).expect("find tree");

		let Signature = Handle.signature().expect("signature");

		Handle
			.commit(
				Some("HEAD"),
				&Signature,
				&Signature,
				"fixture",
				&Object,
				&[],
			)
			.expect("commit")
			.to_string()
	}

	/// Named, default, namespace and re-exported types resolve to their
	/// defining modules; an external package is skipped; a back-edge in a cycle
	/// merges its names into the active module.
	#[test]
	fn ResolvesNamedDefaultNamespaceAndReexportsAcrossCycles() {
		let Scratch = Temp::New("closure");

		let Revision = Commit(
			&Scratch.Root,
			&[
				(
					"src/a.ts",
					"import { B } from './b.js';\n\
					 import Default from './default.js';\n\
					 import * as ns from './ns.js';\n\
					 import { Re } from './barrel.js';\n\
					 import { Missing } from 'external-pkg';\n\
					 export class A { b: B; d: Default; n: ns.Thing; r: Re; }\n\
					 export class Helper { h: number = 0; }\n",
				),
				(
					"src/b.ts",
					"import { A, Helper } from './a.js';\n\
					 export class B { a: A; h: Helper; }\n",
				),
				(
					"src/default.ts",
					"class Default { value: number = 1; }\n\
					 export default Default;\n",
				),
				(
					"src/ns.ts",
					"export class Thing { x: number = 0; }\n\
					 export class Unused { y: number = 0; }\n",
				),
				("src/leaf.ts", "export class Re { z: number = 0; }\n"),
				("src/barrel.ts", "export { Re } from './leaf.js';\n"),
			],
		);

		let Session = crate::Query::Demand::Session::Struct::Open(
			&Scratch.Root,
			&Revision,
		)
		.expect("open");

		let Text = Session.Read("src/a.ts").expect("read");

		let Dependencies =
			Session.Imported("src/a.ts", &Text).expect("closure");

		let Paths:Vec<&str> =
			Dependencies.iter().map(|Each| Each.Path.as_str()).collect();

		assert_eq!(
			Paths,
			vec![
				"src/default.ts",
				"src/ns.ts",
				"src/leaf.ts",
				"src/a.ts",
				"src/b.ts",
			],
			"dependencies precede importers and the barrel resolves to its leaf"
		);

		assert!(
			!Paths.iter().any(|Each| Each.contains("external")),
			"an external package with no pinned blob is skipped"
		);

		let Leaf = Dependencies
			.iter()
			.find(|Each| Each.Path == "src/leaf.ts")
			.expect("leaf dependency");

		assert_eq!(Leaf.Names, vec!["Re".to_string()]);

		let Namespace = Dependencies
			.iter()
			.find(|Each| Each.Path == "src/ns.ts")
			.expect("namespace dependency");

		assert_eq!(
			Namespace.Names,
			vec!["Thing".to_string()],
			"only the member read through the namespace is resolved"
		);

		let Default = Dependencies
			.iter()
			.find(|Each| Each.Path == "src/default.ts")
			.expect("default dependency");

		assert_eq!(Default.Names, vec!["Default".to_string()]);

		let Cycle = Dependencies
			.iter()
			.find(|Each| Each.Path == "src/a.ts")
			.expect("demanded module is in its own cycle closure");

		assert!(Cycle.Names.contains(&"A".to_string()));

		assert!(
			Cycle.Names.contains(&"Helper".to_string()),
			"back-edge names are merged into the active module: {:?}",
			Cycle.Names
		);
	}
}
