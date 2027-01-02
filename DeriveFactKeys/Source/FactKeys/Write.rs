//! # DeriveFactKeys::FactKeys::Write: write changed key artifacts atomically
//!
//! ## Contract
//!
//! - `Fn(RepoRoot) -> Result<usize, String>`: render both artifacts, compare
//!   each with the file on disk, and write only changed files through
//!   `Hosted::File::Writes::WriteAtomic` (unique sibling temporary file and rename).
//!   Returns the number of files changed.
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
pub fn Fn(RepoRoot: &std::path::Path) -> Result<usize, String> {
	let Artifacts = super::Compute::Fn(RepoRoot)?;

	let mut Changed = 0usize;

	for (Relative, Text) in [
		(super::Constants::KeysRust, Artifacts.Keys.as_str()),
		(super::Constants::Certificate, Artifacts.Certificate.as_str()),
	] {
		let Absolute = RepoRoot.join(Relative);

		if Hosted::File::Writes::Same::Text(&Absolute, Text).unwrap_or(false) {
			println!("unchanged {Relative}");

			continue;
		}

		Hosted::File::Writes::WriteAtomic::Fn(&Absolute, Text)
			.map_err(|Why| format!("{}: {Why}", Absolute.display()))?;

		Changed += 1;

		println!("wrote {Relative}");
	}

	println!(
		"derived keys: SCMMethods={}, LanguageFeatureChannels={}",
		Artifacts.SCM.len(),
		Artifacts.Language.len()
	);

	Ok(Changed)
}
