//! # Provenance::Digest::Declared::Output_With: classify and digest one declared output over one derived snapshot

/// Classify and digest one declared output, reading derived sections from one
/// caller-owned snapshot when present.
pub fn Fn(
	Root: &Path,

	Declared: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> ModelDigest_RowRow {
	let (Path, Section) = match Declared.split_once('#') {
		Some((Path, _)) => (Path, true),

		None => (Declared, false),
	};

	let Policy = match Contract::Is_Build_Only(Path) {
		true => "BuildOnly",

		false => "CheckedIn",
	};

	let Full = Root.join(Path);

	let (Kind, SHA, Bytes) = if Section && Path == "Target/Knowledge.redb" {
		match Section_Digest(Root, Declared, Snapshot) {
			Some(Ok((SHA, Bytes))) => ("Section", SHA, Bytes),

			_ => ("Missing", String::new(), 0),
		}
	} else if Full.is_file() {
		match File(&Full) {
			Ok((SHA, Bytes)) => {
				(
					match Section {
						true => "Section",

						false => "File",
					},
					SHA,
					Bytes,
				)
			},

			Err(_) => ("Missing", String::new(), 0),
		}
	} else if Full.is_dir() {
		match Directory(&Full) {
			Ok((SHA, Bytes)) => ("Directory", SHA, Bytes),

			Err(_) => ("Missing", String::new(), 0),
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

use crate::Provenance::Contract;
use crate::Provenance::Digest::Section::Digest::Fn as Section_Digest;
use crate::Provenance::Digest::Tree::Directory::Fn as Directory;
use crate::Provenance::Digest::Tree::File::Fn as File;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
