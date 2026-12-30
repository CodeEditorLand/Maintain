//! # CLI::Run::Generate::WorkspaceTopology: derive or check the workspace topology
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `WorkspaceTopology` verb over the registry
//!   row `Maintain.WorkspaceTopology` on `Catalog::Shared_Machine()`.
//!   - With `--Check`, runs `WorkspaceTopology::Check::Fn` read-only (collects
//!     the topology, audits every owned manifest/alias section and reports
//!     every drift finding); writes nothing.
//!   - Otherwise runs `Catalog::Emit_One` (write-if-changed through
//!     `Machine::Emit`: both typed projections and every owned manifest
//!     section), and prints the changed-file count.
//! - `MUST` keep all input reading, auditing, rendering and splicing in
//!   `Build::Resolution::WorkspaceTopology::{Collect,Render,Splice,Check,
//!   Emit}`; this handler only maps the verb to the registry row and gate.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::Build::Resolution::WorkspaceTopology::Domain::Domain`.
//! - Emit is a write path (owned files only change when bytes differ).

/// Derive or check the typed workspace topology projections and owned manifest
/// sections.
///
/// # Errors
///
/// Returns a refused error when the derivation refuses or the workspace
/// topology gate reports drift.
pub fn Fn(Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID = "Maintain.WorkspaceTopology";

	if Check {
		crate::Build::Resolution::WorkspaceTopology::Check::Fn(&LandRoot)
			.map_err(::Generator::Runtime::Error::Enum::Refused)?;

		println!("workspace-topology: current");

		return Ok(());
	}

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, Machine, &LandRoot)
		.ok_or_else(|| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"derivation `{ID}` is not registered"
			))
		})?
		.map_err(|Why| {
			::Generator::Runtime::Error::Enum::Refused(Why.to_string())
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	println!("workspace-topology: {Changed} file(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Root;
