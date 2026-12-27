//! # Derive::FactKeys::Write: write changed key artifacts atomically
//!
//! ## Contract
//!
//! - `Fn(RepoRoot) -> Result<usize, String>`: render both artifacts, compare
//!   each with the file on disk, and write only changed files through a sibling
//!   temporary file and rename. Returns the number of files changed.
//! - `MUST` leave unchanged files untouched.
//!
//! ## Limits
//!
//! - Does not lock concurrent generators; each file is replaced atomically.

/// Write changed key artifacts under `RepoRoot`, returning the changed count.
///
/// # Errors
///
/// Returns an error when an input cannot be derived or a file cannot be
/// written or renamed.
pub fn Fn(RepoRoot:&std::path::Path) -> Result<usize, String> {
	let Artifacts = super::Compute::Fn(RepoRoot)?;

	let mut Changed = 0usize;

	for (Relative, Text) in [
		(super::Constants::KeysRust, Artifacts.Keys.as_str()),
		(super::Constants::Certificate, Artifacts.Certificate.as_str()),
	] {
		let Absolute = RepoRoot.join(Relative);

		let Current = std::fs::read_to_string(&Absolute).ok();

		if Current.as_deref() == Some(Text) {
			println!("unchanged {Relative}");

			continue;
		}

		Changed += 1;

		if let Some(Parent) = Absolute.parent() {
			std::fs::create_dir_all(Parent)
				.map_err(|Why| format!("{}: {Why}", Parent.display()))?;
		}

		let mut TemporaryName = Absolute.as_os_str().to_os_string();

		TemporaryName.push(format!(".tmp-{}", std::process::id()));

		let Temporary = std::path::PathBuf::from(TemporaryName);

		std::fs::write(&Temporary, Text)
			.map_err(|Why| format!("{}: {Why}", Temporary.display()))?;

		if let Err(Why) = std::fs::rename(&Temporary, &Absolute) {
			let _ = std::fs::remove_file(&Temporary);

			return Err(format!("{}: {Why}", Absolute.display()));
		}

		println!("wrote {Relative}");
	}

	println!(
		"derived keys: SCMMethods={}, LanguageFeatureChannels={}",
		Artifacts.SCM.len(),
		Artifacts.Language.len()
	);

	Ok(Changed)
}
