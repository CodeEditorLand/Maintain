//! # CLIEliminate::Process::Workspace::Path: the normalized module key

/// One absolute, slash-normalized module key.
pub(in crate::Process) fn Encode(Path: &std::path::Path) -> String {
	let Absolute = match std::path::absolute(Path) {
		Ok(Absolute) => Absolute,

		Err(_) => Path.to_path_buf(),
	};

	Eliminate::Stage::TypeScript::Propagate::Alias::Normalize(
		&Absolute.to_string_lossy(),
	)
}
