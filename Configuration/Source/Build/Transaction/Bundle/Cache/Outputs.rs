//! # Build::Transaction::Bundle::Cache::Outputs: validate, capture and restore workbench bundle outputs

use std::path::Path;

use super::Marker::{File_Row, Marker};

/// Validate and parse the manifest's `files` rows into `(path, sha256)` pairs.
/// Rejects a missing or non-array `files`, unsafe paths, malformed digests,
/// duplicate paths and an empty file list.
#[cfg(test)]
pub(crate) fn Manifest_Files(Text: &str) -> Option<Vec<(String, String)>> {
	let Value: serde_json::Value = serde_json::from_str(Text).ok()?;

	Parse_Manifest_Files(&Value)
}

/// Validate and parse the manifest's `files` rows from an already parsed
/// document.
fn Parse_Manifest_Files(
	Value: &serde_json::Value,
) -> Option<Vec<(String, String)>> {
	let Rows = Value.get("files")?.as_array()?;

	let mut Out: Vec<(String, String)> = Vec::new();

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

/// Whether `At` is a file with exactly `Size` bytes and SHA-256 `Digest`.
pub(crate) fn Matches(At: &Path, Size: u64, Digest: &str) -> bool {
	match Hosted::Digest::Stream::Read(At) {
		Ok((Actual, Actual_Size)) => Actual_Size == Size && Actual == Digest,

		Err(_) => false,
	}
}

/// Whether `At` is a file whose SHA-256 is `Digest`.
fn Matches_Digest(At: &Path, Digest: &str) -> bool {
	Hosted::Digest::Stream::Read(At)
		.map(|(Actual, _)| Actual == Digest)
		.unwrap_or(false)
}

/// Capture the validated bundle outputs as content-addressed objects and return
/// the marker for them, or `None` when the manifest or an output cannot be
/// read or verified. The manifest text is stored as a blob under its digest so
/// a repair can restore a missing manifest.
pub(crate) fn Capture(
	Dir: &Path,

	Out_Directory: &Path,

	Fingerprint: &str,

	Manifest_Digest: &str,
) -> Option<Marker> {
	let Manifest_Path = Out_Directory.join("manifest.json");

	let (Manifest_Actual, _) =
		Hosted::Digest::Stream::Read(&Manifest_Path).ok()?;

	if Manifest_Actual != Manifest_Digest {
		return None;
	}

	let Handle = std::fs::File::open(&Manifest_Path).ok()?;

	let Value: serde_json::Value =
		serde_json::from_reader(std::io::BufReader::new(Handle)).ok()?;

	let Rows = Parse_Manifest_Files(&Value)?;

	if !Hosted::Cache::Object::Store_Path(Dir, Manifest_Digest, &Manifest_Path)
	{
		return None;
	}

	let mut Files: Vec<File_Row> = Vec::with_capacity(Rows.len());

	for (Path, Digest) in Rows {
		let At = Out_Directory.join(&Path);

		let (Actual, Size) = Hosted::Digest::Stream::Read(&At).ok()?;

		if Actual != Digest {
			return None;
		}

		if !Hosted::Cache::Object::Store_Path(Dir, &Digest, &At) {
			return None;
		}

		Files.push(File_Row { Path, Size, Digest });
	}

	Some(Marker {
		Fingerprint: Fingerprint.to_string(),
		Manifest: Manifest_Digest.to_string(),
		Files,
	})
}

/// Restore missing or altered bundle outputs (and the manifest) from verified
/// content-addressed objects. Returns the number of files written, or `None`
/// when a required object is missing, corrupt or cannot be written; the caller
/// then falls back to the full stage.
pub(crate) fn Restore(
	Dir: &Path,

	Out_Directory: &Path,

	Marker: &Marker,
) -> Option<usize> {
	std::fs::create_dir_all(Out_Directory).ok()?;

	let mut Restored = 0usize;

	let Manifest_At = Out_Directory.join("manifest.json");

	if !Matches_Digest(&Manifest_At, &Marker.Manifest) {
		let Bytes = Hosted::Cache::Object::Read(Dir, &Marker.Manifest)?;

		Hosted::File::Writes::WriteAtomicBytes::Fn(&Manifest_At, &Bytes).ok()?;

		let _ = Hosted::Scan::Cache::Invalidate_Any(&Manifest_At);

		Restored += 1;
	}

	for Each in &Marker.Files {
		if !crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn(
			&Each.Path,
		) || !Hosted::Digest::Is_Canonical::Fn(&Each.Digest)
		{
			return None;
		}

		let At = Out_Directory.join(&Each.Path);

		if Matches(&At, Each.Size, &Each.Digest) {
			continue;
		}

		let Bytes = Hosted::Cache::Object::Read(Dir, &Each.Digest)?;

		if Bytes.len() as u64 != Each.Size {
			return None;
		}

		Hosted::File::Writes::WriteAtomicBytes::Fn(&At, &Bytes).ok()?;

		let _ = Hosted::Scan::Cache::Invalidate_Any(&At);

		Restored += 1;
	}

	Some(Restored)
}
