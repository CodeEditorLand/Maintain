//! # Gate::Check::Surface::Codegen_Check: codegen, template and folded generator freshness
//!
//! ## Contract
//!
//! - `Fn`: `Maintain Codegen --Check` for every generator (R19), the template
//!   projection dry-run (`Template::Run::Fn`), Services manifest/declaration
//!   parity, the Mountain store-derived `Configuration/Generated/Rest` emit
//!   comparison and the TrackModel derivation comparison. All five are the
//!   freshness checks formerly carried by separate Gate rows; they run under
//!   the one retained `CodegenCheck` row with its complete declared inputs.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Run every generator dry-run and the folded freshness checks; return the
/// first difference or failure.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Changed = crate::Codegen::Engine::All::Fn::Fn(&LandRoot, true)
		.map_err(|Each| Each.to_string())?;

	match Changed.is_empty() {
		true => {},

		false => {
			return Err(format!(
				"codegen tree differs from the generator: {}",
				Changed.join(", ")
			));
		},
	}

	if crate::Template::Run::Fn::Fn(&LandRoot, true, None)
		.map_err(|Each| Each.to_string())?
	{
		return Err(String::from(
			"generated template projections differ from their authored sources; run `Maintain Template` to regenerate",
		));
	}

	crate::Gate::Check::Surface::Services_Parity::Fn()
		.map_err(|Each| format!("services parity: {Each}"))?;

	crate::Gate::Check::Surface::Mountain_Source_Generated_Check::Fn()?;

	crate::Gate::Check::Surface::Track_Model_Check::Fn()?;

	Ok(())
}
