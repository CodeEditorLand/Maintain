//! # Knowledge::Publish: an Element says what it made, into the store
//!
//! ## What this is
//!
//! Digests everything at an address and writes one `Artefact` record for it. No
//! JSON: the record is the declaration, and the store is the only medium.
//!
//! ## Why it exists
//!
//! A producer is the only thing that knows what it produced. Letting it write that
//! fact once - with a digest - removes the convention where a consumer guesses a
//! path and discovers the guess was wrong at package time.
//!
//! ## What it refuses
//!
//! - An absent address: publishing a path nothing produced is a phantom mapping,
//!   and it is refused here rather than discovered by a failing bundle.
//! - A record without a digest: bytes that cannot be checked are not an artefact,
//!   they are a directory name.

use std::path::Path;

use crate::Identity::Digest;
use crate::Knowledge::{Database, Record, Table};
use Knowledge::Table;
use crate::Verify::Replay;

/// Publish one artefact and return the record that was written.
pub fn Fn(
	Store:&Path,

	Element:&str,

	Kind:&str,

	At:&str,

	Variant:&str,

	Round:u64,
) -> Result<Record::Artefact::Type, String> {
	let Address = Path::new(At);

	let Digest = match Digest_Of(Address) {
		Ok(Each) => Each,

		Err(Why) => return Err(Why),
	};

	let Artefact = Record::Artefact::Type {
		Schema:Record::Artefact::SCHEMA.to_string(),

		Element:Element.to_string(),

		Kind:Kind.to_string(),

		At:At.to_string(),

		Digest,

		Variant:Variant.to_string(),

		Round,
	};

	let Bytes = serde_json::to_vec(&Artefact).map_err(|Each| format!("{Each}"))?;

	let Database = match Database::Type::Open(Store) {
		Ok(Each) => Each,

		Err(_) => Database::Type::Fn(Store).map_err(|Each| format!("{Each}"))?,
	};

	Database
		.Write(Table::Artefact, &Artefact.Key(), Bytes.as_slice())
		.map_err(|Each| format!("{Each}"))?;

	Ok(Artefact)
}

/// The digest of everything at one address: a file, or a tree.
///
/// One address, one digest: a file is hashed as its bytes, a tree as its sorted
/// relative paths and contents, so the same tree at two locations hashes the same.
pub fn Digest_Of(At:&Path) -> Result<String, String> {
	if At.is_file() {
		let Bytes = std::fs::read(At).map_err(|Each| format!("{}: {Each}", At.display()))?;

		return Ok(Digest::Type::Fn(&Bytes).Text().to_string());
	}

	if !At.is_dir() {
		return Err(format!("artefact absent: `{}`", At.display()));
	}

	let Files = Replay::Collect(At).map_err(|Each| format!("{Each}"))?;

	let mut Bytes:Vec<u8> = Vec::new();

	for (Relative, Full) in &Files {
		let Content =
			std::fs::read(Full).map_err(|Each| format!("{}: {Each}", Full.display()))?;

		Bytes.extend_from_slice(Relative.as_bytes());

		Bytes.push(0);

		Bytes.extend_from_slice(&Content);

		Bytes.push(0);
	}

	Ok(Digest::Type::Fn(&Bytes).Text().to_string())
}