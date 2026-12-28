//! # WorkspaceTopology::Check: the workspace topology drift gate
//!
//! ## Contract
//!
//! - `Findings(Root)`: build the topology and return its drift findings.
//! - `Fn(Root)`: fail with every finding rendered deterministically; pass only
//!   when the checked-in `package.json` export maps and internal dependency
//!   entries, `tsconfig*.json` path maps, vitest/Astro source-alias blocks,
//!   root `Cargo.toml` workspace members and internal dependencies, member
//!   crate internal edges and ownership inputs all match the projection.
//! - `Validate(Options)`: adapter for `Validate::Registry::All`.
//! - `MUST` never stop at the first finding and never write.
//!
//! ## Limits
//!
//! - Reports only; repairs belong to `Emit::Fn`. External dependency entries
//!   are never inspected for changes.

/// Return the workspace topology drift findings for one root.
pub fn Findings(Root:&Path) -> Result<Vec<super::Model::Finding>, String> {

	let Map = super::Collect::Build(Root)?;

	Ok(Map.Findings)
}

/// Fail with every topology finding; pass only when none remains.
pub fn Fn(Root:&Path) -> Result<(), String> {

	let Findings = Findings(Root)?;

	if Findings.is_empty() {
		return Ok(());
	}

	let Lines:Vec<String> = Findings
		.iter()
		.map(|Each| {
			format!("[{}] {}: {}", Each.Kind, Each.Subject, Each.Detail)
		})
		.collect();

	Err(Lines.join("\n"))
}

/// Run the workspace topology validator and map every finding to a report
/// error.
pub fn Validate(
	Options:&crate::Validate::Options::Struct,
) -> crate::Validate::Report::Report {

	let Root = Options.Root_Path();

	let mut Report = crate::Validate::Report::Report::New("workspace-topology");

	match super::Collect::Build(&Root) {
		Err(Error) => Report.Error("build workspace topology", &Error),

		Ok(Map) => {
			if Map.Findings.is_empty() {
				Report.Pass(
					"package exports, tsconfig paths, source aliases, Cargo \
					 workspace members/dependencies and ownership inputs match \
					 the topology projection",
					&format!(
						"packages={} exports={} package-edges={} pins={} \
						 tsconfig-paths={} source-aliases={} crates={} \
						 workspace-dependencies={} crate-edges={} \
						 ownership-inputs={}",
						Map.Packages.len(),

						Map.Exports.len(),

						Map.Dependencies.len(),

						Map.Pins.len(),

						Map.Tsconfig_Paths.len(),

						Map.Source_Aliases.len(),

						Map.Crates.len(),

						Map.Workspace_Dependencies.len(),

						Map.Crate_Edges.len(),

						Map.Ownership_Inputs.len(),
					),
				);
			} else {
				for Finding in &Map.Findings {
					Report.Error(
						&format!(
							"workspace topology {} [{}]",

							Finding.Subject, Finding.Kind
						),

						&Finding.Detail,
					);
				}

				Report.Info(
					"regenerate the workspace topology projections and owned \
					 manifest sections",
					super::Contract::Regen_Command,
				);
			}
		},
	}

	Report
}

use std::path::Path;
