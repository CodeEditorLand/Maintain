//! # CLI::Run::Generate::Derivations: one catalog-driven verb for every registered domain
//!
//! ## Contract
//!
//! - `Fn(Operation) -> Type<()>`: the `Derivations` verb over
//!   `Derivation::Catalog` and the process-wide `Catalog::Shared_Machine()`
//!   (facts prelude included):
//!   - `List` (default): print `Id`, `Version` and `Description` for every
//!     registered domain; writes nothing;
//!   - `Emit [--Only <id,...>]`: ensure facts with `Facts::Ensure::Auto`, then
//!     `Catalog::Emit_One` per selected domain so every artifact is written
//!     write-if-changed through `Machine::Emit`; prints the changed count per
//!     domain;
//!   - `Check [--Only <id,...>]`: verify facts read-only with
//!     `Facts::Ensure::Check`, then `Catalog::Check_One` per selected domain;
//!     names every stale or missing artifact and exits 1 when any remain;
//!     writes nothing.
//! - `MUST` keep every domain's input construction, derivation and artifact
//!   projection in `Derivation::Catalog` and the owning domain module; this
//!   handler only maps one verb onto the catalog rows, so a new catalog row is
//!   reachable from the CLI without a second hand-written handler.
//!
//! ## Limits
//!
//! - Domains that need inputs beyond a repository root (NLS locale overrides)
//!   are emitted with their catalog defaults; callers with other options use
//!   `Machine::Emit::<Domain>` directly.
//! - `Emit` writes artifacts only; fact regeneration is delegated to
//!   `Facts::Ensure::Auto` and the shared prelude.

/// The `Derivations` operations.
pub mod Verb {
	/// One catalog-driven derivation operation.
	#[derive(clap::Subcommand, Debug, Clone)]
	pub enum Enum {
		/// Print every registered domain id, version and description.
		#[command(name = "List")]
		List,

		/// Derive and write every selected domain's artifacts when bytes
		/// differ.
		#[command(name = "Emit")]
		Emit {
			/// Restrict to these domain ids (comma-separated or repeated);
			/// empty selects every registered domain.
			#[arg(long = "Only", alias = "only", value_delimiter = ',')]
			Only:Vec<String>,
		},

		/// Derive and report stale or missing artifacts without writing.
		#[command(name = "Check")]
		Check {
			/// Restrict to these domain ids (comma-separated or repeated);
			/// empty selects every registered domain.
			#[arg(long = "Only", alias = "only", value_delimiter = ',')]
			Only:Vec<String>,
		},
	}
}

/// Resolve the requested ids against the catalog, preserving catalog order.
fn Select(Only:&[String]) -> Result<Vec<&'static str>, String> {
	if Only.is_empty() {
		return Ok(crate::Derivation::Catalog::Ids());
	}

	let mut Wanted:Vec<&str> = Vec::new();

	for Id in Only {
		if crate::Derivation::Catalog::Find(Id).is_none() {
			return Err(format!(
				"unknown derivation id `{Id}`; registered: {}",
				crate::Derivation::Catalog::Ids().join(", ")
			));
		}

		if !Wanted.contains(&Id.as_str()) {
			Wanted.push(Id.as_str());
		}
	}

	Ok(crate::Derivation::Catalog::Ids()
		.into_iter()
		.filter(|Each| Wanted.contains(Each))
		.collect())
}

/// List, emit or check the registered derivation domains.
pub fn Fn(Operation:Option<Verb::Enum>) -> Type<()> {
	match Operation.unwrap_or(Verb::Enum::List) {
		Verb::Enum::List => {
			for Entry in crate::Derivation::Catalog::All() {
				println!(
					"{}\t{}\t{}",
					Entry.Id, Entry.Version, Entry.Description
				);
			}

			Ok(())
		},

		Verb::Enum::Emit { Only } => {
			let LandRoot = Root::Fn::Fn()?;

			let Selected =
				Select(&Only).map_err(crate::Runtime::Error::Enum::Refused)?;

			crate::Facts::Ensure::Auto(&LandRoot)
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			let Machine = crate::Derivation::Catalog::Shared_Machine();

			let mut Failures:Vec<String> = Vec::new();

			for Id in Selected {
				let Result = crate::Derivation::Catalog::Emit_One(
					Id, Machine, &LandRoot,
				)
				.unwrap_or_else(|| {
					Err(Hosted::Derivation::Error::Fn(
						Id,
						"registered domain disappeared from the catalog",
					))
				});

				match Result {
					Ok(Emitted) => {
						let Changed =
							Emitted.iter().filter(|Each| Each.Changed).count();

						match Emitted.is_empty() {
							true => println!("{Id}: no artifacts"),

							false => {
								println!(
									"{Id}: {Changed} of {} artifact(s) changed",
									Emitted.len()
								)
							},
						}
					},

					Err(Why) => {
						println!("{Id}: failed: {Why}");

						Failures.push(format!("{Id}: {Why}"));
					},
				}
			}

			if !Failures.is_empty() {
				return Err(crate::Runtime::Error::Enum::Refused(format!(
					"derivations failed: {}",
					Failures.join("; ")
				)));
			}

			Ok(())
		},

		Verb::Enum::Check { Only } => {
			let LandRoot = Root::Fn::Fn()?;

			let Selected =
				Select(&Only).map_err(crate::Runtime::Error::Enum::Refused)?;

			crate::Facts::Ensure::Check(&LandRoot)
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			let Machine = crate::Derivation::Catalog::Shared_Machine();

			let mut Stale:Vec<String> = Vec::new();

			for Id in Selected {
				let Result = crate::Derivation::Catalog::Check_One(
					Id, Machine, &LandRoot,
				)
				.unwrap_or_else(|| {
					Err(Hosted::Derivation::Error::Fn(
						Id,
						"registered domain disappeared from the catalog",
					))
				});

				match Result {
					Ok(Problems) if Problems.is_empty() => {
						println!("{Id}: current");
					},

					Ok(Problems) => {
						for Problem in Problems {
							println!("{Id}: {Problem}");

							Stale.push(format!("{Id}: {Problem}"));
						}
					},

					Err(Why) => {
						println!("{Id}: failed: {Why}");

						Stale.push(format!("{Id}: {Why}"));
					},
				}
			}

			if !Stale.is_empty() {
				return Err(crate::Runtime::Error::Enum::Refused(format!(
					"derivation artifacts are stale: {}",
					Stale.join("; ")
				)));
			}

			println!("derivations: current");

			Ok(())
		},
	}
}

use crate::Runtime::{Error::Result::Type, Root};
