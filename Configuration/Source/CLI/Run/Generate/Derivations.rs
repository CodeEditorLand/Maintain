//! # CLI::Run::Generate::Derivations: one catalog-driven verb for every registered domain
//!
//! ## Contract
//!
//! - `Fn(Operation) -> Type<()>`: the `Derivations` verb over
//!   `Derivation::Catalog` and the process-wide `Catalog::Shared_Machine()`
//!   (facts prelude included):
//!   - `List` (default): print `ID`, `Version` and `Description` for every
//!     registered domain; writes nothing;
//!   - `Emit [--Only <id,...>]`: ensure facts with `Facts::Ensure::Auto`, then
//!     `Catalog::Emit_One` per selected domain so every artifact is written
//!     write-if-changed through `Machine::Emit`; prints the changed count per
//!     domain;
//!   - `Check [--Only <id,...>]`: verify facts read-only with
//!     `Facts::Ensure::Check`, then `Catalog::Check_One` per selected domain;
//!     names every stale or missing artifact and exits 1 when any remain;
//!     writes nothing.
//!   - Opt-in session: with the `Reactor` Cargo feature and
//!     `LAND_REACTOR_DERIVATIONS` truthy, `Emit` and `Check` route each
//!     selected id through one `Derivation::Session` handle (single-owner
//!     `Operations` with single-flight per `(Kind, ID, Root)`, bounded
//!     in-flight permits, timeout, cancellation and a bounded outcome ledger)
//!     instead of the synchronous `Catalog::{Emit_One,Check_One}` loop. The
//!     printed lines, change counts and refusal messages are unchanged; the
//!     fact ensure/check stays in front of the session and `Check` keeps the
//!     worker-thread `Facts::Read_Only` guard. Without the feature or env the
//!     synchronous path below is exactly the default.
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
	pub enum DerivationsVerbEnum {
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
			Only: Vec<String>,
		},

		/// Derive and report stale or missing artifacts without writing.
		#[command(name = "Check")]
		Check {
			/// Restrict to these domain ids (comma-separated or repeated);
			/// empty selects every registered domain.
			#[arg(long = "Only", alias = "only", value_delimiter = ',')]
			Only: Vec<String>,
		},
	}
}

/// Resolve the requested ids against the catalog, preserving catalog order.
fn Select(Only: &[String]) -> Result<Vec<&'static str>, String> {
	if Only.is_empty() {
		return Ok(crate::Derivation::Catalog::IDs());
	}

	let mut Wanted: Vec<&str> = Vec::new();

	for ID in Only {
		if crate::Derivation::Catalog::Find(ID).is_none() {
			return Err(format!(
				"unknown derivation id `{ID}`; registered: {}",
				crate::Derivation::Catalog::IDs().join(", ")
			));
		}

		if !Wanted.contains(&ID.as_str()) {
			Wanted.push(ID.as_str());
		}
	}

	Ok(crate::Derivation::Catalog::IDs()
		.into_iter()
		.filter(|Each| Wanted.contains(Each))
		.collect())
}

/// List, emit or check the registered derivation domains.
pub fn Fn(Operation: Option<Verb::DerivationsVerbEnum>) -> ErrorResultType<()> {
	match Operation.unwrap_or(Verb::DerivationsVerbEnum::List) {
		Verb::DerivationsVerbEnum::List => {
			for Entry in crate::Derivation::Catalog::All() {
				println!(
					"{}\t{}\t{}",
					Entry.ID, Entry.Version, Entry.Description
				);
			}

			Ok(())
		},

		Verb::DerivationsVerbEnum::Emit { Only } => {
			let LandRoot = Root::Fn::Fn()?;

			let Selected = Select(&Only).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			#[cfg(feature = "Reactor")]
			{
				if crate::Derivation::Session::Requested() {
					return Emit_Proactor(&LandRoot, &Selected);
				}
			}

			::Facts::Ensure::Auto_Gated(&LandRoot).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			let Machine = crate::Derivation::Catalog::Shared_Machine();

			let mut Failures: Vec<String> = Vec::new();

			for ID in Selected {
				match crate::Derivation::Catalog::Emit_One(
					ID, Machine, &LandRoot,
				)
				.unwrap_or_else(|| {
					Err(Hosted::Derivation::Error::Fn(
						ID,
						"registered domain disappeared from the catalog",
					))
				}) {
					Ok(Emitted) => {
						let Changed =
							Emitted.iter().filter(|Each| Each.Changed).count();

						match Emitted.is_empty() {
							true => println!("{ID}: no artifacts"),

							false => {
								println!(
									"{ID}: {Changed} of {} artifact(s) changed",
									Emitted.len()
								)
							},
						}
					},

					Err(Why) => {
						println!("{ID}: failed: {Why}");

						Failures.push(format!("{ID}: {Why}"));
					},
				}
			}

			if !Failures.is_empty() {
				return Err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						format!("derivations failed: {}", Failures.join("; ")),
					),
				);
			}

			Ok(())
		},

		Verb::DerivationsVerbEnum::Check { Only } => {
			let LandRoot = Root::Fn::Fn()?;

			let Selected = Select(&Only).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			#[cfg(feature = "Reactor")]
			{
				if crate::Derivation::Session::Requested() {
					return Check_Proactor(&LandRoot, &Selected);
				}
			}

			::Facts::Ensure::Check(&LandRoot).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			let Machine = crate::Derivation::Catalog::Shared_Machine();

			let mut Stale: Vec<String> = Vec::new();

			for ID in Selected {
				match crate::Derivation::Catalog::Check_One(
					ID, Machine, &LandRoot,
				)
				.unwrap_or_else(|| {
					Err(Hosted::Derivation::Error::Fn(
						ID,
						"registered domain disappeared from the catalog",
					))
				}) {
					Ok(Problems) if Problems.is_empty() => {
						println!("{ID}: current");
					},

					Ok(Problems) => {
						for Problem in Problems {
							println!("{ID}: {Problem}");

							Stale.push(format!("{ID}: {Problem}"));
						}
					},

					Err(Why) => {
						println!("{ID}: failed: {Why}");

						Stale.push(format!("{ID}: {Why}"));
					},
				}
			}

			if !Stale.is_empty() {
				return Err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						format!(
							"derivation artifacts are stale: {}",
							Stale.join("; ")
						),
					),
				);
			}

			println!("derivations: current");

			Ok(())
		},
	}
}

/// `Emit` through one `Derivation::Session` handle on a current-thread runtime.
///
/// Prints the same per-id lines and returns the same refusal text as the
/// synchronous loop above.
#[cfg(feature = "Reactor")]
fn Emit_Proactor(
	LandRoot: &std::path::Path,

	Selected: &[&'static str],
) -> ErrorResultType<()> {
	::Facts::Ensure::Auto_Gated(LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(Why) => {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!("derivation session runtime: {Why}"),
				),
			);
		},
	};

	Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = crate::Derivation::Session::Start(
			crate::Derivation::Session::Options::default(),
			|_| {},
		);

		let mut Failures: Vec<String> = Vec::new();

		for ID in Selected {
			match Handle.Emit(*ID, LandRoot).await {
				Ok(Emitted) => {
					let Changed =
						Emitted.iter().filter(|Each| Each.Changed).count();

					match Emitted.is_empty() {
						true => println!("{ID}: no artifacts"),

						false => {
							println!(
								"{ID}: {Changed} of {} artifact(s) changed",
								Emitted.len()
							)
						},
					}
				},

				Err(Why) => {
					println!("{ID}: failed: {Why}");

					Failures.push(format!("{ID}: {Why}"));
				},
			}
		}

		if !Failures.is_empty() {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!("derivations failed: {}", Failures.join("; ")),
				),
			);
		}

		Ok(())
	})
}

/// `Check` through one `Derivation::Session` handle on a current-thread
/// runtime; every `Check` job runs read-only.
///
/// Prints the same per-id lines and returns the same refusal text as the
/// synchronous loop above.
#[cfg(feature = "Reactor")]
fn Check_Proactor(
	LandRoot: &std::path::Path,

	Selected: &[&'static str],
) -> ErrorResultType<()> {
	::Facts::Ensure::Check(LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(Why) => {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!("derivation session runtime: {Why}"),
				),
			);
		},
	};

	Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = crate::Derivation::Session::Start(
			crate::Derivation::Session::Options::default(),
			|_| {},
		);

		let mut Stale: Vec<String> = Vec::new();

		for ID in Selected {
			match Handle.Check(*ID, LandRoot).await {
				Ok(Problems) if Problems.is_empty() => {
					println!("{ID}: current");
				},

				Ok(Problems) => {
					for Problem in Problems {
						println!("{ID}: {Problem}");

						Stale.push(format!("{ID}: {Problem}"));
					}
				},

				Err(Why) => {
					println!("{ID}: failed: {Why}");

					Stale.push(format!("{ID}: {Why}"));
				},
			}
		}

		if !Stale.is_empty() {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!(
						"derivation artifacts are stale: {}",
						Stale.join("; ")
					),
				),
			);
		}

		println!("derivations: current");

		Ok(())
	})
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
