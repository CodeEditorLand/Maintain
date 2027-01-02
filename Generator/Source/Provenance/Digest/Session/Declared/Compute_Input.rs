//! # Provenance::Digest::Session::Declared::Compute_Input: classify and digest one declared input

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Compute_Input(
		&self,

		Path: &str,
	) -> ModelDigest_RowRow {
		let Has_Glob = Path.contains('*') || Path.contains('?');

		if Path.is_empty()
			|| (!Pathish(Path) && !Has_Glob)
			|| (Path.contains(' ') && !Path.contains('/'))
		{
			return Symbolic(Path);
		}

		if Path.starts_with("Target/Knowledge.redb#") {
			if let Some(Ok((SHA, Bytes))) = self.Section_Digest(Path) {
				return ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("File"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		let Full = self.Root.join(Path);

		if Full.is_file() {
			if let Some((SHA, Bytes)) = self.File_Digest(&Full) {
				return ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("File"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		if Full.is_dir() {
			if let Some((SHA, Bytes)) = self.Directory_Digest(&Full) {
				return ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("Directory"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		if Has_Glob {
			if let Some((SHA, Bytes)) = self.Glob_Digest(Path) {
				return ModelDigest_RowRow {
					Path: Path.to_string(),

					Kind: String::from("Glob"),

					SHA256: SHA,

					Bytes,

					Policy: String::new(),
				};
			}
		}

		match Pathish(Path) {
			true => Missing(Path),

			false => Symbolic(Path),
		}
	}
}

use crate::Provenance::Digest::Declared::Missing::Fn as Missing;
use crate::Provenance::Digest::Declared::Pathish::Fn as Pathish;
use crate::Provenance::Digest::Declared::Symbolic::Fn as Symbolic;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
