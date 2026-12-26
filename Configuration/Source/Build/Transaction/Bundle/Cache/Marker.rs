//! # Build::Transaction::Bundle::Cache::Marker: per-key bundle-cache records and collection

/// Header line of every marker file.
const HEADER:&str = "# land-bundle-cache marker v1";

/// Prefix of the per-key record file names inside the cache directory.
pub(crate) const RECORD_PREFIX:&str = "bundle-";

/// Suffix of the per-key record file names inside the cache directory.
pub(crate) const RECORD_SUFFIX:&str = ".rec";

/// Prefix of sibling temp files written by this cache (records and blobs).
pub(crate) const TEMP_PREFIX:&str = ".bundle-cache.land-tmp-";

/// One recorded output file of the bundle: relative path, size and SHA-256.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct File_Row {
	pub(crate) Path:String,

	pub(crate) Size:u64,

	pub(crate) Digest:String,
}

/// One recorded bundle result: the input fingerprint, the manifest digest and
/// the manifest's output files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marker {
	pub(crate) Fingerprint:String,

	pub(crate) Manifest:String,

	pub(crate) Files:Vec<File_Row>,
}

/// Render the marker deterministically.
pub(crate) fn Render(Marker:&Marker) -> String {
	let mut Text = String::from(HEADER);

	Text.push('\n');

	Text.push_str("fingerprint\t");

	Text.push_str(&Marker.Fingerprint);

	Text.push('\n');

	Text.push_str("manifest\t");

	Text.push_str(&Marker.Manifest);

	Text.push('\n');

	for Each in &Marker.Files {
		let _ = writeln!(
			Text,
			"file\t{}\t{}\t{}",
			Each.Size,
			Each.Digest,
			Escape(&Each.Path)
		);
	}

	Text
}

/// Parse marker text; a missing header, unknown row, duplicate/missing row,
/// unsafe path or malformed value rejects the whole marker (a miss, never a
/// false hit).
pub(crate) fn Parse(Text:&str) -> Option<Marker> {
	let mut Lines = Text.lines();

	if Lines.next()? != HEADER {
		return None;
	}

	let mut Fingerprint:Option<String> = None;

	let mut Manifest:Option<String> = None;

	let mut Files:Vec<File_Row> = Vec::new();

	for Line in Lines {
		if Line.is_empty() {
			continue;
		}

		let mut Parts = Line.split('\t');

		match Parts.next()? {
			"fingerprint" => {
				let Value = Parts.next()?;

				if Parts.next().is_some()
					|| !Is_Digest(Value)
					|| Fingerprint.is_some()
				{
					return None;
				}

				Fingerprint = Some(Value.to_string());
			},

			"manifest" => {
				let Value = Parts.next()?;

				if Parts.next().is_some()
					|| !Is_Digest(Value)
					|| Manifest.is_some()
				{
					return None;
				}

				Manifest = Some(Value.to_string());
			},

			"file" => {
				let Size = Parts.next()?.parse::<u64>().ok()?;

				let Digest = Parts.next()?;

				let Path = Unescape(Parts.next()?)?;

				if Parts.next().is_some()
					|| !Is_Digest(Digest)
					|| !Valid_Path(&Path)
					|| Files.iter().any(|Each| Each.Path == Path)
				{
					return None;
				}

				Files.push(File_Row { Path, Size, Digest:Digest.to_string() });
			},

			_ => return None,
		}
	}

	let Fingerprint = Fingerprint?;

	let Manifest = Manifest?;

	if Files.is_empty() {
		return None;
	}

	Some(Marker { Fingerprint, Manifest, Files })
}

/// Whether `Path` is a safe relative path below the bundle directory.
fn Valid_Path(Path:&str) -> bool {
	crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn(Path)
}

/// The record file of one fingerprint inside the cache directory.
pub(crate) fn Record_Path(Dir:&Path, Fingerprint:&str) -> PathBuf {
	Dir.join(format!("{RECORD_PREFIX}{Fingerprint}{RECORD_SUFFIX}"))
}

/// Read the marker for `Fingerprint`; missing, malformed or mismatched is
/// `None`.
pub(crate) fn Read(Dir:&Path, Fingerprint:&str) -> Option<Marker> {
	let Text = std::fs::read_to_string(Record_Path(Dir, Fingerprint)).ok()?;

	let Parsed = Parse(&Text)?;

	if Parsed.Fingerprint != Fingerprint {
		return None;
	}

	Some(Parsed)
}

/// Atomically record `Marker` in `Dir`, leaving identical bytes untouched and
/// pruning this cache's stale temp files older than `Grace`. Returns
/// `(recorded, pruned)`: `recorded` is false when the write failed; `pruned`
/// is the number of leftover temp files removed from the cache and blob
/// directories. Cache I/O never panics.
pub(crate) fn Write(
	Dir:&Path,

	Marker:&Marker,

	Grace:std::time::Duration,
) -> (bool, u64) {
	let At = Record_Path(Dir, &Marker.Fingerprint);

	let Text = Render(Marker);

	let Recorded = if std::fs::read_to_string(&At).ok().as_deref()
		== Some(Text.as_str())
	{
		true
	} else {
		match std::fs::create_dir_all(Dir) {
			Ok(()) => {
				let Temp = Dir.join(format!(
					"{TEMP_PREFIX}{}-{}",
					std::process::id(),
					NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
				));

				match std::fs::write(&Temp, Text.as_bytes()) {
					Ok(()) => {
						match std::fs::rename(&Temp, &At) {
							Ok(()) => true,

							Err(_) => {
								let _ = std::fs::remove_file(&Temp);

								false
							},
						}
					},

					Err(_) => {
						let _ = std::fs::remove_file(&Temp);

						false
					},
				}
			},

			Err(_) => false,
		}
	};

	let Pruned =
		Sweep_Temps(Dir, Grace) + Sweep_Temps(&Dir.join("blobs"), Grace);

	(Recorded, Pruned)
}

/// Remove leftover cache temp files older than `Grace`; a younger temp file
/// may belong to a concurrent writer and is left alone. Unknown files are
/// never touched.
fn Sweep_Temps(Dir:&Path, Grace:std::time::Duration) -> u64 {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return 0;
	};

	let Now = std::time::SystemTime::now();

	let mut Removed = 0u64;

	for Entry in Entries.flatten() {
		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if !Name.starts_with(TEMP_PREFIX) {
			continue;
		}

		let Old = Entry
			.metadata()
			.ok()
			.and_then(|Meta| Meta.modified().ok())
			.and_then(|Time| Now.duration_since(Time).ok())
			.map(|Age| Age >= Grace)
			.unwrap_or(false);

		if Old && std::fs::remove_file(Entry.path()).is_ok() {
			Removed += 1;
		}
	}

	Removed
}

/// One parseable record seen by collection.
struct Live {
	Fingerprint:String,

	Path:PathBuf,

	Modified:std::time::SystemTime,

	Data:Marker,
}

/// Keep the `Keep` record and at most `Max_Records` newest others; delete
/// records beyond the cap and content-addressed blobs no remaining record
/// references once they are older than `Grace`. Returns the number of record
/// and blob files removed. Best effort: failures are ignored because a cache
/// that cannot be collected is still correct.
pub(crate) fn Collect(
	Dir:&Path,

	Keep:&str,

	Max_Records:usize,

	Grace:std::time::Duration,
) -> u64 {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return 0;
	};

	let mut Records:Vec<Live> = Vec::new();

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		let Some(Rest) = Name.strip_prefix(RECORD_PREFIX) else {
			continue;
		};

		let Some(Fingerprint) = Rest.strip_suffix(RECORD_SUFFIX) else {
			continue;
		};

		if Fingerprint.is_empty() {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Some(Marker) = Parse(&Text) else {
			continue;
		};

		if Marker.Fingerprint != Fingerprint {
			continue;
		}

		let Modified = Entry
			.metadata()
			.and_then(|Meta| Meta.modified())
			.unwrap_or(std::time::SystemTime::UNIX_EPOCH);

		Records.push(Live {
			Fingerprint:Fingerprint.to_string(),
			Path,
			Modified,
			Data:Marker,
		});
	}

	let mut Removed = 0u64;

	while Max_Records > 0 && Records.len() > Max_Records {
		let Some(Index) = Records
			.iter()
			.enumerate()
			.filter(|(_, Each)| Each.Fingerprint != Keep)
			.min_by(|(_, Left), (_, Right)| {
				Left.Modified
					.cmp(&Right.Modified)
					.then_with(|| Left.Fingerprint.cmp(&Right.Fingerprint))
			})
			.map(|(Index, _)| Index)
		else {
			break;
		};

		let Victim = Records.remove(Index);

		if std::fs::remove_file(&Victim.Path).is_ok() {
			Removed += 1;
		}
	}

	let mut Referenced:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Each in &Records {
		Referenced.insert(Each.Data.Manifest.clone());

		for File in &Each.Data.Files {
			Referenced.insert(File.Digest.clone());
		}
	}

	let Blobs = Dir.join("blobs");

	if let Ok(Entries) = std::fs::read_dir(&Blobs) {
		let Now = std::time::SystemTime::now();

		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if !Is_Digest(&Name) || Referenced.contains(&*Name) {
				continue;
			}

			let Old = Entry
				.metadata()
				.ok()
				.and_then(|Meta| Meta.modified().ok())
				.and_then(|Time| Now.duration_since(Time).ok())
				.map(|Age| Age >= Grace)
				.unwrap_or(false);

			if Old && std::fs::remove_file(Entry.path()).is_ok() {
				Removed += 1;
			}
		}
	}

	Removed
}

/// Escape a path onto one record line.
fn Escape(Value:&str) -> String {
	let mut Out = String::with_capacity(Value.len());

	for Ch in Value.chars() {
		match Ch {
			'\\' => Out.push_str("\\\\"),

			'\t' => Out.push_str("\\t"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			Other => Out.push(Other),
		}
	}

	Out
}

/// Reverse `Escape`; an unknown escape rejects the record.
fn Unescape(Value:&str) -> Option<String> {
	let mut Out = String::with_capacity(Value.len());

	let mut Chars = Value.chars();

	while let Some(Ch) = Chars.next() {
		if Ch != '\\' {
			Out.push(Ch);

			continue;
		}

		match Chars.next()? {
			'\\' => Out.push('\\'),

			't' => Out.push('\t'),

			'n' => Out.push('\n'),

			'r' => Out.push('\r'),

			_ => return None,
		}
	}

	Some(Out)
}

/// A 64-character lower-case hex SHA-256.
pub(crate) fn Is_Digest(Value:&str) -> bool {
	Value.len() == 64
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}

/// Distinguishes sibling temp files written by one process.
static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
};
