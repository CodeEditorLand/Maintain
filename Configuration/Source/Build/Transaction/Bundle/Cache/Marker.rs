//! # Build::Transaction::Bundle::Cache::Marker: per-fingerprint bundle-cache records on Hosted::Cache::Manager
//!
//! ## Contract
//!
//! - `Struct` is the typed record: the input fingerprint, the manifest digest
//!   and the manifest's output files (`File_Row`: relative path, size,
//!   SHA-256). Records are stored as `Hosted::Cache::Manager` entries under
//!   namespace `maintain-bundle`, name and source the input fingerprint and
//!   producer `FORMAT`; content-addressed output bytes stay in
//!   `blobs/<sha256>`.
//! - `Read(Dir, Fingerprint) -> Option<Marker>`: `Manager::Read` validates the
//!   envelope identity and payload type, then the record's fingerprint, digest
//!   shapes, safe paths, duplicate paths and non-empty file list are checked.
//!   Missing, stale, corrupt or invalid is `None`, never a false hit.
//! - `Write(Dir, Marker, Grace) -> (bool, u64)`: `Manager::Write` atomically
//!   replaces the entry, then `Manager::Collect_Keeping` sweeps stale
//!   `.land-cache-*` temp files in the cache and blob directories while
//!   protecting the just-written entry. Returns `(recorded, pruned)`.
//! - `Collect(Dir, Keep, Max_Records, Grace) -> u64`:
//!   `Manager::Collect_Keeping` evicts the oldest entries beyond `Max_Records`
//!   while protecting `Keep`, then removes content-addressed blobs no remaining
//!   valid record references once they are older than `Grace`. Returns record
//!   and blob files removed.
//! - `Lease(Dir, Fingerprint, Grace, Max_Records) -> Option<Lease::Guard>`:
//!   advisory lease on one fingerprint's slot for an in-flight hit, repair or
//!   capture so a concurrent collection never evicts the entry under it.
//!
//! ## Limits
//!
//! - Best effort: collection failures are ignored because a cache that cannot
//!   be collected is still correct. Unknown files and non-canonical blob names
//!   are never touched.
//! - Record eviction uses the manager's `Updated` timestamp; `Write` refreshes
//!   it on every recorded or repaired entry.

/// Record/key format version; bump when the record semantics change.
pub(crate) const FORMAT:&str = "land-bundle-cache/2";

/// Cache namespace in `Hosted::Cache::Manager`.
const NAMESPACE:&str = "maintain-bundle";

/// Prefix of sibling temp files written by this cache (blobs and outputs); the
/// shared manager sweeps the same prefix below the cache root.
pub(crate) const TEMP_PREFIX:&str = Hosted::Cache::Manager::Temp_Prefix;

/// One recorded output file of the bundle: relative path, size and SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct File_Row {
	pub(crate) Path:String,

	pub(crate) Size:u64,

	pub(crate) Digest:String,
}

/// One recorded bundle result: the input fingerprint, the manifest digest and
/// the manifest's output files.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Marker {
	pub(crate) Fingerprint:String,

	pub(crate) Manifest:String,

	pub(crate) Files:Vec<File_Row>,
}

/// Whether `Path` is a safe relative path below the bundle directory.
fn Valid_Path(Path:&str) -> bool {
	crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn(Path)
}

/// Whether `Marker` is a complete, internally consistent record for
/// `Fingerprint`: canonical digests, safe unique output paths and a non-empty
/// file list.
fn Valid(Marker:&Marker, Fingerprint:&str) -> bool {
	if Marker.Fingerprint != Fingerprint
		|| !Hosted::Digest::Is_Canonical::Fn(Fingerprint)
		|| !Hosted::Digest::Is_Canonical::Fn(&Marker.Manifest)
		|| Marker.Files.is_empty()
	{
		return false;
	}

	let mut Seen:std::collections::BTreeSet<&str> =
		std::collections::BTreeSet::new();

	for Each in &Marker.Files {
		if !Valid_Path(&Each.Path)
			|| !Hosted::Digest::Is_Canonical::Fn(&Each.Digest)
			|| !Seen.insert(Each.Path.as_str())
		{
			return false;
		}
	}

	true
}

/// The manager key for one input fingerprint.
pub(crate) fn Key_Of(Fingerprint:&str) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Key::Key::Of(NAMESPACE, Fingerprint, FORMAT, Fingerprint)
		.ok()
}

/// The manager for `Dir` under `Grace` and `Max_Records` (`0` unbounded).
pub(crate) fn Manager_Of(
	Dir:&std::path::Path,

	Grace:std::time::Duration,

	Max_Records:usize,
) -> Hosted::Cache::Manager::Manager {
	let Limits = Hosted::Cache::Limits {
		Temp_Grace:Grace,

		Max_Entries:Max_Records,

		Max_Age:None,

		Max_Bytes:None,

		..Hosted::Cache::Limits::default()
	};

	Hosted::Cache::Manager::Manager::New(
		Dir,
		Hosted::Cache::Policy::Struct::Persistent().With_Limits(Limits),
	)
}

/// Read the record for `Fingerprint`; missing, stale, malformed or mismatched
/// is `None`.
pub(crate) fn Read(Dir:&std::path::Path, Fingerprint:&str) -> Option<Marker> {
	let Key = Key_Of(Fingerprint)?;

	let Manager = Manager_Of(Dir, std::time::Duration::from_secs(300), 0);

	match Manager.Read::<Marker>(&Key) {
		Hosted::Cache::Manager::Read::Hit(Record) => {
			Valid(&Record, Fingerprint).then_some(Record)
		},

		_ => None,
	}
}

/// Atomically record `Marker` in `Dir` through the shared manager and prune
/// stale temp files older than `Grace`. Returns `(recorded, pruned)`.
pub(crate) fn Write(
	Dir:&std::path::Path,

	Marker:&Marker,

	Grace:std::time::Duration,
) -> (bool, u64) {
	let Some(Key) = Key_Of(&Marker.Fingerprint) else {
		return (false, 0);
	};

	let Manager = Manager_Of(Dir, Grace, 0);

	let Recorded = Manager.Write(&Key, Marker).is_ok();

	(
		Recorded,
		Manager.Collect_Keeping(&Key).Temps_Removed
			+ Sweep_Hosted_Temps(Dir, Grace),
	)
}

/// Remove stale sibling temporaries left by
/// `Hosted::File::WriteAtomicBytes` in `Dir` and `Dir/blobs`.
fn Sweep_Hosted_Temps(Dir:&std::path::Path, Grace:std::time::Duration) -> u64 {
	let mut Removed = 0u64;

	for Each in [Dir.to_path_buf(), Dir.join("blobs")] {
		let Ok(Entries) = std::fs::read_dir(&Each) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			if !Hosted::File::WriteAtomicBytes::Is_Temp(&Name.to_string_lossy())
			{
				continue;
			}

			if Older_Than(&Entry.path(), Grace)
				&& std::fs::remove_file(Entry.path()).is_ok()
			{
				Removed += 1;
			}
		}
	}

	Removed
}

/// Take an advisory lease on `Fingerprint`'s slot for the duration of one
/// in-flight hit, repair or capture.
pub(crate) fn Lease(
	Dir:&std::path::Path,

	Fingerprint:&str,

	Grace:std::time::Duration,

	Max_Records:usize,
) -> Option<Hosted::Cache::Lease::Guard> {
	let Key = Key_Of(Fingerprint)?;

	Manager_Of(Dir, Grace, Max_Records).Lease(&Key)
}

/// Whether `At` was modified at least `Grace` ago.
fn Older_Than(At:&std::path::Path, Grace:std::time::Duration) -> bool {
	std::fs::metadata(At)
		.ok()
		.and_then(|Meta| Meta.modified().ok())
		.and_then(|Time| Time.elapsed().ok())
		.map(|Age| Age >= Grace)
		.unwrap_or(false)
}

/// Keep the `Keep` entry and at most `Max_Records` newest others, delete
/// content-addressed blobs no remaining record references once they are older
/// than `Grace`, and return the number of record and blob files removed.
pub(crate) fn Collect(
	Dir:&std::path::Path,

	Keep:&str,

	Max_Records:usize,

	Grace:std::time::Duration,
) -> u64 {
	let Manager = Manager_Of(Dir, Grace, Max_Records);

	let Snapshot = match Key_Of(Keep) {
		Some(Key) => Manager.Collect_Keeping(&Key),

		None => Manager.Collect(),
	};

	let mut Removed = Snapshot
		.Evicted
		.saturating_add(Snapshot.Expired)
		.saturating_add(Snapshot.Corrupt_Removed);

	let mut Referenced:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Entry in Manager.Entries() {
		if Entry.Namespace != NAMESPACE {
			continue;
		}

		let Ok(Parsed) = serde_json::from_value::<Marker>(Entry.Payload) else {
			continue;
		};

		if !Valid(&Parsed, &Entry.Name) {
			continue;
		}

		Referenced.insert(Parsed.Manifest.clone());

		for File in &Parsed.Files {
			Referenced.insert(File.Digest.clone());
		}
	}

	let Blobs = Dir.join("blobs");

	if let Ok(Entries) = std::fs::read_dir(&Blobs) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if !Hosted::Digest::Is_Canonical::Fn(&Name)
				|| Referenced.contains(&*Name)
			{
				continue;
			}

			if Older_Than(&Entry.path(), Grace)
				&& std::fs::remove_file(Entry.path()).is_ok()
			{
				Removed += 1;
			}
		}
	}

	Removed += Sweep_Hosted_Temps(Dir, Grace);

	Removed
}
