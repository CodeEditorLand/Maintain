//! # Tools::TauriSurface::Operation::Generate: render the artefacts, write changed ones (or report stale ones under `Check`), and return the exit code.
//!
//! ## Contract
//!
//! - `Fn`: Render the artefacts, write changed ones (or report stale ones under `Check`), and return the exit code.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Render the artefacts, write changed ones (or report stale ones under
/// `Check`), and return the exit code.
pub(in crate::Tools::TauriSurface) fn Fn(Root: &std::path::Path, Check: bool) -> Result<i32, String> {
	let Rendered = RenderArtifacts(Root)?;

	let mut Changed = 0usize;

	for (RelativePath, Text) in &Rendered.Files {
		let AbsolutePath = Root.join(RelativePath);

		if Hosted::Scan::File::Text(&AbsolutePath).ok().as_deref()
			== Some(Text.as_str())
		{
			println!("unchanged {RelativePath}");

			continue;
		}

		Changed += 1;

		if Check {
			eprintln!("stale {RelativePath}");

			continue;
		}

		::Runtime::Project::Fn(&AbsolutePath, Text)?;

		let _ = Hosted::Scan::Cache::Note_Write(Root, &[AbsolutePath.clone()]);

		println!("wrote {RelativePath}");
	}

	let Required =
		Rendered.Required.keys().cloned().collect::<Vec<_>>().join(", ");

	println!(
		"registered commands: {}; required webview permissions: {Required}",
		Rendered.Commands.len()
	);

	if Check && Changed > 0 {
		eprintln!("{Changed} artifact(s) stale; run `{REGENERATE_COMMAND}`");

		return Ok(1);
	}

	Ok(0)
}

use crate::Tools::TauriSurface::Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND;
use crate::Tools::TauriSurface::Surface::Render::All::Fn as RenderArtifacts;
use crate::Tools::TauriSurface::Validation::Check::Fn as Check;
