//! # Gate::Check::Surface::Template_Check: `Maintain Gate` covers the generated template projections
//!
//! ## Contract
//!
//! - `Fn`: run the one template projection (`Template::Run::Fn`) in its dry-run
//!   form and refuse when any projected artefact (Element index, `.npmrc`,
//!   `.config/land/generated/profiles/*.toml`, `pairings.toml`, `aliases.toml`,
//!   Cargo config, tsconfig check) differs from what its authored source would
//!   render.
//! - `MUST` reuse the same projection the `Maintain Template` writer and
//!   `Maintain Template --Check` read (mechanism: one `Template::Run::Fn::Fn`
//!   call); no second list of projected files lives here.
//! - `MUST NOT` write: the dry-run flag is always `true`.
//! - Refuses with the regeneration command in the detail so a stale generated
//!   profile matrix is fixed by `Maintain Template`, never by hand-editing the
//!   generated files.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.
//! - Does not name which artefact differs: `Maintain Template --Check` and the
//!   per-file `Show` lines report that; this gate keeps `Maintain Gate` honest
//!   about the generated route-profile matrix.

/// Whether every generated template projection equals what its authored source
/// would render.
///
/// # Errors
///
/// Returns a message naming the regeneration command when any projection is
/// stale, or the renderer's error when a projection cannot be read.
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	match crate::Template::Run::Fn::Fn(&LandRoot, true, None) {
		Ok(false) => Ok(()),

		Ok(true) => {
			Err(String::from(
				"generated template projections differ from their authored \
				 sources (Element index, .npmrc, \
				 .config/land/generated/{profiles,pairings.toml,aliases.toml}, \
				 Cargo config, tsconfig check): run `Maintain Template` to \
				 regenerate, then `Maintain Template --Check` to confirm",
			))
		},

		Err(Each) => Err(format!("template projections: {Each}")),
	}
}
