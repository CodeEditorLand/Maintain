//! # Query::Demand::Session::Imported: resolve the relative class imports of one pinned module
//!
//! ## Contract
//!
//! - `Imported(&self, Locator, Text) -> Result<Vec<Dependency>, String>`:
//!   returns the imported modules of `Locator`, dependencies first, each
//!   carrying the exported class names the importer names.
//! - `MUST` read every imported blob at the pinned revision through
//!   `Session::Read`, so the closure is pinned exactly like the primary module.
//! - `MUST` include only imports whose target actually declares an exported
//!   class of that name (`Derive::Editor::Extract::Import::Has`); an imported
//!   interface, constant or function names no projectable type and is skipped.
//! - Refuses a module that does not parse and a closure larger than 64 modules.
//!
//! ## Limits
//!
//! - Resolves only relative specifiers (`./`, `../`); a package import names
//!   something outside the pinned tree and is skipped rather than guessed.
//! - Cycles are broken at the first active module; a class only reachable
//!   through the cycle may stay unprojected.

impl super::Struct {
	/// Resolve the relative class imports of one pinned module, dependencies
	/// first.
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

		let Modules = self.Modules(Locator, Text)?;

		self.Visit(Modules, &mut Active, &mut Ordered)?;

		Ok(Ordered)
	}

	/// The class modules one module imports, grouped by target locator.
	fn Modules(
		&self,

		Locator:&str,

		Text:&str,
	) -> Result<Vec<(String, String, Vec<String>)>, String> {
		let Imports =
			crate::Derive::Editor::Extract::Import::Read::Fn(Text, Locator)
				.map_err(|Errors| {
					format!("{Locator} did not parse: {}", Errors.join("; "))
				})?;

		let mut Out:Vec<(String, String, Vec<String>)> = Vec::new();

		for Each in Imports {
			let Candidates = crate::Query::Demand::Evaluation::Locate::Fn(
				Locator, &Each.From,
			);

			for Candidate in Candidates {
				let Declared = match self.Read(&Candidate) {
					Ok(It) => It,

					Err(_) => continue,
				};

				let Has = crate::Derive::Editor::Extract::Import::Has::Fn(
					&Declared, &Candidate, &Each.Name,
				)
				.map_err(|Errors| {
					format!("{Candidate} did not parse: {}", Errors.join("; "))
				})?;

				match Has {
					true => {},

					false => continue,
				}

				match Out
					.iter()
					.position(|Each| Each.0.as_str() == Candidate.as_str())
				{
					Some(Index) => {
						if !Out[Index].2.contains(&Each.Name) {
							Out[Index].2.push(Each.Name.clone());
						}
					},

					None => {
						Out.push((
							Candidate.clone(),
							Declared,
							vec![Each.Name.clone()],
						))
					},
				}

				break;
			}
		}

		Ok(Out)
	}

	/// Visit imported modules depth-first so dependencies precede importers.
	fn Visit(
		&self,

		Modules:Vec<(String, String, Vec<String>)>,

		Active:&mut Vec<String>,

		Ordered:&mut Vec<Dependency>,
	) -> Result<(), String> {
		for (Path, Text, Names) in Modules {
			if Active.contains(&Path) {
				continue;
			}

			Active.push(Path.clone());

			let Children = self.Modules(&Path, &Text)?;

			self.Visit(Children, Active, Ordered)?;

			Active.pop();

			match Ordered
				.iter_mut()
				.find(|Each| Each.Path.as_str() == Path.as_str())
			{
				Some(Existing) => {
					for Name in Names {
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

					Ordered.push(Dependency { Names, Path, Text });
				},
			}
		}

		Ok(())
	}
}

use crate::Query::Demand::Evaluation::Dependency::Struct as Dependency;
