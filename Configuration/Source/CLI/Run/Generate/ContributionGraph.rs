//! # CLI::Run::Generate::ContributionGraph: derive, emit or check the contribution graph
//!
//! ## Contract
//!
//! - `Fn(Operation) -> Type<()>`: the `ContributionGraph` verb over the shared
//!   `Hosted::Derivation::Machine` and the `ContributionGraph::Derive::Domain`
//!   adapter:
//!   - `Emit` (also the default when no operation is given): ensures the Rest
//!     fact tree is fresh, then `Catalog::Emit_One` for
//!     `Maintain.ContributionGraph` emits the generated Rust/TypeScript
//!     projections, report and certificate write-if-changed through
//!     `Machine::Emit::<Domain>` and prints the changed-artifact count;
//!   - `Check`: ensures facts read-only and runs
//!     `ContributionGraph::Gate::Check(&Root)` (freshness and invariants);
//!     writes nothing and exits 1 on findings. The gate is intentionally not
//!     `Catalog::Check_One`: it also verifies the graph digest, schema, row
//!     counts, compiled table digest and error findings, which the generic
//!     artifact-freshness check does not own.
//! - `MUST` keep all fact reading, joining and rendering in
//!   `ContributionGraph::{Facts,Compute,Render}`; this handler only maps the
//!   verb to `Catalog::Emit_One` / `Gate::Check`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::ContributionGraph::Derive`.
//! - `Emit` is a write path (artifacts only change when bytes differ).

/// The `ContributionGraph` operations.
pub mod Verb {
	/// One contribution-graph operation.
	#[derive(clap::Subcommand, Debug, Clone)]
	pub enum Enum {
		/// Emit the generated projections, report and certificate.
		#[command(name = "Emit")]
		Emit,

		/// Verify freshness and invariants without writing.
		#[command(name = "Check")]
		Check,
	}
}

/// Derive, emit or check the VS Code contribution graph projections.
pub fn Fn(Operation:Option<Verb::Enum>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Check = matches!(Operation, Some(Verb::Enum::Check));

	match Check {
		true => crate::Facts::Ensure::Check(&LandRoot),

		false => crate::Facts::Ensure::Auto(&LandRoot),
	}
	.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	match Operation.unwrap_or(Verb::Enum::Emit) {
		Verb::Enum::Emit => {
			let ID = <crate::ContributionGraph::Derive::Domain as Hosted::Derivation::Domain>::ID;

			let Emitted = crate::Derivation::Catalog::Emit_One(
				ID,
				crate::Derivation::Catalog::Shared_Machine(),
				&LandRoot,
			)
			.ok_or_else(|| {
				::Generator::Runtime::Error::Enum::Refused(format!(
					"derivation `{ID}` is not registered"
				))
			})?
			.map_err(|Why| {
				::Generator::Runtime::Error::Enum::Refused(Why.to_string())
			})?;

			let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

			println!("contribution graph: {Changed} artifact(s) changed");
		},

		Verb::Enum::Check => {
			// The gate derives through the shared machine; hold the facts
			// prelude read-only so a stale fact tree refuses instead of being
			// regenerated during a check.
			let _Read_Only = crate::Facts::Read_Only::Enter();

			crate::ContributionGraph::Gate::Check(&LandRoot)
				.map_err(::Generator::Runtime::Error::Enum::Refused)?;

			println!("contribution graph: current");
		},
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
