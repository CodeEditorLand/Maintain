//! # Provenance::Check::Verify::Gate: gate form over the provenance findings

/// Gate form: succeed when there are no findings, otherwise name the first
/// finding with its regeneration step and the total count.
pub fn Fn(Root: &Path) -> Result<(), String> {
	let Findings = super::Fn::Fn(Root)?;

	match Findings.first() {
		None => Ok(()),

		Some(First) => {
			Err(format!(
				"{} [{}] {}: {} (regen: {}); {} provenance finding(s) total",
				First.ID,
				First.Kind,
				First.Path,
				First.Detail,
				First.Regen,
				Findings.len()
			))
		},
	}
}

use std::path::Path;
