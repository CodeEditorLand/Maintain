//! # Build::Driver::Export::Bundle::Target_Artifact: locate one Cargo target artefact across workspace and standalone target directories

/// Locate the first existing relative target artefact.
///
/// Candidates are tried workspace-first (`<Root>/Target/<Level>/<Relative>`),
/// then standalone (`<Root>/Element/Mountain/Target/<Level>/<Relative>`), for
/// each relative path in order. When none exists the first workspace
/// candidate is returned so callers report a stable expected path.
pub(crate) fn Fn(
	Root: &std::path::Path,

	Level: &str,

	Relatives: &[String],

	Matches: impl Fn(&std::path::Path) -> bool,
) -> std::path::PathBuf {
	let Workspace = Root
		.join(Common::Profile::Layout::Build::TargetDirectory::Const)
		.join(Level);

	let Standalone = Root.join("Element/Mountain/Target").join(Level);

	let mut Candidates: Vec<std::path::PathBuf> = Vec::new();

	for Relative in Relatives {
		Candidates.push(Workspace.join(Relative));

		Candidates.push(Standalone.join(Relative));
	}

	if let Some(Found) = Candidates.iter().find(|Each| Matches(Each)) {
		return Found.clone();
	}

	Candidates.into_iter().next().unwrap_or(Workspace)
}
