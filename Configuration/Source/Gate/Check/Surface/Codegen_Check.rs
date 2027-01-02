//! # Gate::Check::Surface::Internal::Codegen_Check: codegen, template and folded generator freshness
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

	crate::Gate::Check::Surface::Checks::Services_Parity::Fn()
		.map_err(|Each| format!("services parity: {Each}"))?;

	crate::Gate::Check::Surface::Internal::Mountain_Source_Generated_Check::Fn()?;

	crate::Gate::Check::Surface::Checks::Track_Model_Check::Fn()?;

	match crate::Provenance::Check::Fn(&LandRoot) {
		Err(Error) => return Err(format!("provenance: {Error}")),

		Ok(Findings) if !Findings.is_empty() => {
			let Shown: Vec<String> = Findings
				.iter()
				.take(8)
				.map(|Each| {
					format!(
						"{} {}: {} (regen: {})",
						Each.ID, Each.Path, Each.Detail, Each.Regen
					)
				})
				.collect();

			return Err(format!(
				"provenance: {} finding(s): {}",
				Findings.len(),
				Shown.join("; ")
			));
		},

		Ok(_) => {},
	}

	let Options = ::ValidateModel::Options::ValidateModelOptionsRow {
		Root: Some(LandRoot.clone()),
		..Default::default()
	};

	let Projection_Report =
		crate::Validate::Check::Generated_Projection_Freshness::Run(&Options);

	let Projection_Errors: Vec<String> = Projection_Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	if !Projection_Errors.is_empty() {
		return Err(format!(
			"generated projection freshness: {}",
			Projection_Errors.join("; ")
		));
	}

	Ok(())
}
