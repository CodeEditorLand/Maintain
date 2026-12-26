//! # Build::Transaction::Frontend::Marker: the single frontend-cache marker record

/// Marker format version; bump when the record semantics change.
pub(crate) const FORMAT:&str = "land-frontend-cache/1";

/// Header line of every marker file.
const HEADER:&str = "# land-frontend-cache marker v1";

/// Marker file name inside the cache directory.
pub(crate) const FILE:&str = "frontend.rec";

/// Prefix of sibling marker temp files written by `Write`.
pub(crate) const TEMP_PREFIX:&str = ".frontend.rec.land-tmp-";

/// One recorded frontend stage result: the input fingerprint, the Sky pages
/// content digest and the materialized frontend metadata digest. A `-` value
/// means the corresponding tree was absent when the marker was recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marker {
	pub(crate) Fingerprint:String,

	pub(crate) Sky:String,

	pub(crate) Outputs:String,
}

/// Render the marker deterministically.
pub(crate) fn Render(Marker:&Marker) -> String {
	format!(
		"{HEADER}\nfingerprint\t{}\nsky\t{}\noutputs\t{}\n",
		Marker.Fingerprint, Marker.Sky, Marker.Outputs
	)
}

/// Parse marker text; a missing header, unknown row, duplicate/missing row or
/// malformed value rejects the whole marker (a miss, never a false hit).
pub(crate) fn Parse(Text:&str) -> Option<Marker> {
	let mut Lines = Text.lines();

	if Lines.next()? != HEADER {
		return None;
	}

	let mut Fingerprint:Option<String> = None;

	let mut Sky:Option<String> = None;

	let mut Outputs:Option<String> = None;

	for Line in Lines {
		let (Key, Value) = Line.split_once('\t')?;

		match Key {
			"fingerprint" => {
				if Fingerprint.is_some() {
					return None;
				}

				Fingerprint = Some(Value.to_string());
			},

			"sky" => {
				if Sky.is_some() {
					return None;
				}

				Sky = Some(Value.to_string());
			},

			"outputs" => {
				if Outputs.is_some() {
					return None;
				}

				Outputs = Some(Value.to_string());
			},

			_ => return None,
		}
	}

	let Marker =
		Marker { Fingerprint:Fingerprint?, Sky:Sky?, Outputs:Outputs? };

	if !Is_Value(&Marker.Fingerprint)
		|| !Is_Value(&Marker.Sky)
		|| !Is_Value(&Marker.Outputs)
	{
		return None;
	}

	Some(Marker)
}

/// A marker value is `-` or a 64-character lower-case hex SHA-256.
fn Is_Value(Value:&str) -> bool {
	Value == "-"
		|| (Value.len() == 64
			&& Value.bytes().all(|Each| {
				Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each)
			}))
}

/// Read the marker from `Dir`; missing or malformed is `None`.
pub(crate) fn Read(Dir:&std::path::Path) -> Option<Marker> {
	Parse(&std::fs::read_to_string(Dir.join(FILE)).ok()?)
}

/// Atomically record `Marker` in `Dir`, leaving identical bytes untouched and
/// pruning this cache's stale temp files older than `Grace`. Returns
/// `(recorded, pruned)`: `recorded` is false when the write failed; `pruned`
/// is the number of leftover temp files removed. Cache I/O never panics.
pub(crate) fn Write(
	Dir:&std::path::Path,

	Marker:&Marker,

	Grace:std::time::Duration,
) -> (bool, u64) {
	let At = Dir.join(FILE);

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

	(Recorded, Sweep_Temps(Dir, Grace))
}

/// Remove leftover marker temp files older than `Grace`; a younger temp file
/// may belong to a concurrent writer and is left alone. Unknown files in the
/// cache directory are never touched.
fn Sweep_Temps(Dir:&std::path::Path, Grace:std::time::Duration) -> u64 {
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

/// Distinguishes sibling marker temp files written by one process.
static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
