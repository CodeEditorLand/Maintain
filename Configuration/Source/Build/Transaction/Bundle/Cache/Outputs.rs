//! # Build::Transaction::Bundle::Cache::Outputs: validate, capture and restore workbench bundle outputs

use std::path::Path;

use super::Marker::{File_Row, Marker, TEMP_PREFIX};

/// Validate and parse the manifest's `files` rows into `(path, sha256)` pairs.
/// Rejects a missing or non-array `files`, unsafe paths, malformed digests,
/// duplicate paths and an empty file list.
pub(crate) fn Manifest_Files(Text:&str) -> Option<Vec<(String, String)>> {

	let Value:serde_json::Value = serde_json::from_str(Text).ok()?;

	let Rows = Value.get("files")?.as_array()?;

	let mut Out:Vec<(String, String)> = Vec::new();

	for Each in Rows {
		let Path = Each.get("path")?.as_str()?;

		let Digest = Each.get("sha256")?.as_str()?.to_ascii_lowercase();

		if !crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn(Path)

			|| !Hosted::Digest::Is_Canonical::Fn(&Digest)

			|| Out.iter().any(|(Known, _)| Known.as_str() == Path)

		{
			return None;
		}

		Out.push((Path.to_string(), Digest));
	}

	if Out.is_empty() {
		return None;
	}

	Some(Out)
}

/// Lowercase SHA-256 hex digest of `Bytes`.
pub(crate) fn Digest_Of(Bytes:&[u8]) -> String {

	Hosted::Digest::Bytes::Fn(Bytes)
}

/// Whether `At` is a file with exactly `Size` bytes and SHA-256 `Digest`.
pub(crate) fn Matches(At:&Path, Size:u64, Digest:&str) -> bool {

	let Ok(Meta) = std::fs::metadata(At) else {
		return false;
	};

	if !Meta.is_file() || Meta.len() != Size {
		return false;
	}

	let Ok(Bytes) = std::fs::read(At) else {
		return false;
	};

	Digest_Of(&Bytes) == Digest
}

/// Whether `At` is a file whose SHA-256 is `Digest`.
fn Matches_Digest(At:&Path, Digest:&str) -> bool {

	let Ok(Bytes) = std::fs::read(At) else {
		return false;
	};

	Digest_Of(&Bytes) == Digest
}

/// Capture the validated bundle outputs as content-addressed blobs and return
/// the marker for them, or `None` when the manifest or an output cannot be
/// read or verified. The manifest text is stored as a blob under its digest so
/// a repair can restore a missing manifest.
pub(crate) fn Capture(
	Dir:&Path,

	Out_Dir:&Path,

	Fingerprint:&str,

	Manifest_Digest:&str,
) -> Option<Marker> {

	let Text = std::fs::read_to_string(Out_Dir.join("manifest.json")).ok()?;

	if Digest_Of(Text.as_bytes()) != Manifest_Digest {
		return None;
	}

	let Rows = Manifest_Files(&Text)?;

	let Blobs = Dir.join("blobs");

	std::fs::create_dir_all(&Blobs).ok()?;

	if !Blob_Matches(&Blobs.join(Manifest_Digest), Manifest_Digest) {
		Write_Atomic(&Blobs.join(Manifest_Digest), Text.as_bytes()).ok()?;
	}

	let mut Files:Vec<File_Row> = Vec::with_capacity(Rows.len());

	for (Path, Digest) in Rows {
		let Bytes = std::fs::read(Out_Dir.join(&Path)).ok()?;

		if Digest_Of(&Bytes) != Digest {
			return None;
		}

		let Blob = Blobs.join(&Digest);

		if !Blob_Matches(&Blob, &Digest) {
			Write_Atomic(&Blob, &Bytes).ok()?;
		}

		Files.push(File_Row { Path, Size:Bytes.len() as u64, Digest });
	}

	Some(Marker {
		Fingerprint:Fingerprint.to_string(),
		Manifest:Manifest_Digest.to_string(),
		Files,
	})
}

/// Restore missing or altered bundle outputs (and the manifest) from verified
/// content-addressed blobs. Returns the number of files written, or `None`
/// when a required blob is missing, corrupt or cannot be written; the caller
/// then falls back to the full stage.
pub(crate) fn Restore(
	Dir:&Path,

	Out_Dir:&Path,

	Marker:&Marker,
) -> Option<usize> {

	std::fs::create_dir_all(Out_Dir).ok()?;

	let Blobs = Dir.join("blobs");

	let mut Restored = 0usize;

	let Manifest_At = Out_Dir.join("manifest.json");

	if !Matches_Digest(&Manifest_At, &Marker.Manifest) {
		Write_Atomic(
			&Manifest_At,

			&Read_Verified(&Blobs.join(&Marker.Manifest), &Marker.Manifest)?,
		)
		.ok()?;

		Restored += 1;
	}

	for Each in &Marker.Files {
		if !crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn(
			&Each.Path,
		) || !Hosted::Digest::Is_Canonical::Fn(&Each.Digest)

		{
			return None;
		}

		let At = Out_Dir.join(&Each.Path);

		if Matches(&At, Each.Size, &Each.Digest) {
			continue;
		}

		let Bytes = Read_Verified(&Blobs.join(&Each.Digest), &Each.Digest)?;

		if Bytes.len() as u64 != Each.Size {
			return None;
		}

		Write_Atomic(&At, &Bytes).ok()?;

		Restored += 1;
	}

	Some(Restored)
}

/// Whether the blob at `At` has SHA-256 `Digest`.
fn Blob_Matches(At:&Path, Digest:&str) -> bool { Matches_Digest(At, Digest) }

/// Read `At` and verify its SHA-256 is `Digest`.
fn Read_Verified(At:&Path, Digest:&str) -> Option<Vec<u8>> {

	let Bytes = std::fs::read(At).ok()?;

	if Digest_Of(&Bytes) != Digest {
		return None;
	}

	Some(Bytes)
}

/// Write `Bytes` to a sibling temp file and rename it over `At`. The temp
/// name uses this cache's temp prefix so a leftover in `blobs/` is swept by
/// the marker writer; failures remove the temp file.
pub(crate) fn Write_Atomic(At:&Path, Bytes:&[u8]) -> std::io::Result<()> {

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	let Temp = At.with_file_name(format!(
		"{TEMP_PREFIX}{}-{}",

		std::process::id(),

		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	std::fs::write(&Temp, Bytes)?;

	match std::fs::rename(&Temp, At) {
		Ok(()) => Ok(()),

		Err(Why) => {
			let _ = std::fs::remove_file(&Temp);

			Err(Why)
		},
	}
}

/// Distinguishes sibling temp files written by one process.
static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
