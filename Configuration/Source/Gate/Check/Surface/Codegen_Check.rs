//! # Gate::Check::Surface::Codegen_Check: `Maintain Codegen --Check` for every generator (R19): the committed trees must be what the generator would write
//!
//! ## Contract
//!
//! - `Fn`: `Maintain Codegen --Check` for every generator (R19): the
//!   committed trees must be what the generator would write.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// `Maintain Codegen --Check` for every generator (R19): the committed trees
/// must be what the generator would write.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Changed = crate::Codegen::Engine::All::Fn::Fn(&LandRoot, true)
		.map_err(|Each| Each.to_string())?;

	match Changed.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"codegen tree differs from the generator: {}",
				Changed.join(", ")
			))
		},
	}
}
