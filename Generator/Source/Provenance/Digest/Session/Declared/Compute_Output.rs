//! # Provenance::Digest::Session::Declared::Compute_Output: classify and digest one declared output

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Compute_Output(
		&self,

		Declared: &str,
	) -> ModelDigest_RowRow {
		let (Path, Section) = match Declared.split_once('#') {
			Some((Path, _)) => (Path, true),

			None => (Declared, false),
		};

		let Policy = match Contract::Is_Build_Only(Path) {
			true => "BuildOnly",

			false => "CheckedIn",
		};

		let Full = self.Root.join(Path);

		let (Kind, SHA, Bytes) = if Section && Path == "Target/Knowledge.redb" {
			match self.Section_Digest(Declared) {
				Some(Ok((SHA, Bytes))) => ("Section", SHA, Bytes),

				_ => ("Missing", String::new(), 0),
			}
		} else if Full.is_file() {
			match self.File_Digest(&Full) {
				Some((SHA, Bytes)) => {
					(
						match Section {
							true => "Section",

							false => "File",
						},
						SHA,
						Bytes,
					)
				},

				None => ("Missing", String::new(), 0),
			}
		} else if Full.is_dir() {
			match self.Directory_Digest(&Full) {
				Some((SHA, Bytes)) => ("Directory", SHA, Bytes),

				None => ("Missing", String::new(), 0),
			}
		} else {
			("Missing", String::new(), 0)
		};

		ModelDigest_RowRow {
			Path: Declared.to_string(),

			Kind: Kind.to_string(),

			SHA256: SHA,

			Bytes,

			Policy: Policy.to_string(),
		}
	}
}

use crate::Provenance::Contract;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
