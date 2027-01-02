//! # StateAuthority::Support::Source::Input_Digest: digest one file or directory input

/// Digest one repository-relative input: file inputs through the retrying read
/// and SHA-256, directory inputs through the canonical Hosted tree digest.
pub(crate) fn Fn(Root: &std::path::Path, Relative: &str) -> Result<String, String> {
	let At = Root.join(Relative);

	if At.is_dir() {
		let (Digest, _) = Hosted::Digest::Tree::Directory(&At)
			.map_err(|Why| format!("state-authority: {Relative}: {Why}"))?;

		return Ok(Digest);
	}

	Ok(Sha256(&Read(Root, Relative)?))
}

use crate::Support::Source::Read::Fn as Read;
use crate::Support::Source::Sha256::Fn as Sha256;
