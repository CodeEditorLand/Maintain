//! # Provenance::Check::Model::Finding::New: build one provenance finding

impl super::Finding {
	/// Build one finding from its borrowed identity, class, path, detail and
	/// regeneration command.
	pub(in crate::Provenance::Check) fn New(
		ID: &str,

		Kind: Kind,

		Path: &str,

		Detail: String,

		Regen: &str,
	) -> super::Finding {
		super::Finding {
			ID: ID.to_string(),

			Kind,

			Path: Path.to_string(),

			Detail,

			Regen: Regen.to_string(),
		}
	}
}

use crate::Provenance::Check::Kind;
