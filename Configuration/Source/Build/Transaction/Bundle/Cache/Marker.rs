//! # Build::Transaction::Bundle::Cache::Marker: per-fingerprint bundle-cache records on Hosted::Cache::Manager
//!
//! ## Contract
//!
//! - `Struct` is the typed record: the input fingerprint, the manifest digest
//!   and the manifest's output files (`File_Row`: relative path, size,
//!   SHA-256). Records are stored as `Hosted::Cache::Manager` entries under
//!   namespace `maintain-bundle`, name and source the input fingerprint and
//!   producer `FORMAT`; content-addressed output bytes stay in
//!   `objects/<sha256>` through the shared `Hosted::Cache::Object` owner.
//! - `Read(Dir, Fingerprint) -> Option<Marker>`: `Manager::Read` validates the
//!   envelope identity and payload type, then the record's fingerprint, digest
//!   shapes, safe paths, duplicate paths and non-empty file list are checked.
//!   Missing, stale, corrupt or invalid is `None`, never a false hit.
//! - `Write(Dir, Marker, Grace) -> (bool, u64)`: `Manager::Write` atomically
//!   replaces the entry, then `Manager::Collect_Keeping` sweeps stale
//!   `.land-cache-*` temp files in the cache and blob directories while
//!   protecting the just-written entry. Returns `(recorded, pruned)`.
//! - `Collect(Dir, Keep, Max_Records, Grace) -> u64`: delegates to the shared
//!   `Hosted::Cache::Collect::Run` policy with the bundle label, `Keep` and a
//!   content closure over valid `maintain-bundle` manifest/file digests; the
//!   manager evicts entries beyond `Max_Records` while protecting `Keep` and
//!   the object sweep removes unreferenced canonical `objects/` files and stale
//!   temp files once older than `Grace`; returns `Report.Pruned`.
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
pub(crate) const FORMAT: &str = "land-bundle-cache/2";

/// Cache namespace in `Hosted::Cache::Manager`.
const NAMESPACE: &str = "maintain-bundle";

/// Prefix of sibling temp files written by this cache (objects and outputs);
/// the shared manager sweeps the same prefix below the cache root.
pub(crate) const TEMP_PREFIX: &str = Hosted::Cache::Manager::Temp_Prefix;

/// One recorded output file of the bundle: relative path, size and SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct File_Row {
	pub(crate) Path: String,

	pub(crate) Size: u64,

	pub(crate) Digest: String,
}

/// One recorded bundle result: the input fingerprint, the manifest digest and
/// the manifest's output files.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Marker {
	pub(crate) Fingerprint: String,

	pub(crate) Manifest: String,

	pub(crate) Files: Vec<File_Row>,
}

/// Whether `Path` is a safe relative path below the bundle directory.
fn Valid_Path(Path: &str) -> bool {
	crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn(Path)
}

/// Whether `Marker` is a complete, internally consistent record for
/// `Fingerprint`: canonical digests, safe unique output paths and a non-empty
/// file list.
fn Valid(Marker: &Marker, Fingerprint: &str) -> bool {
	if Marker.Fingerprint != Fingerprint
		|| !Hosted::Digest::Is_Canonical::Fn(Fingerprint)
		|| !Hosted::Digest::Is_Canonical::Fn(&Marker.Manifest)
		|| Marker.Files.is_empty()
	{
		return false;
	}

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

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
pub(crate) fn Key_Of(Fingerprint: &str) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Family::Build_Bundle_Marker(NAMESPACE, Fingerprint, FORMAT)
		.ok()
}

/// The manager for `Dir` under `Grace` and `Max_Records` (`0` unbounded).
pub(crate) fn Manager_Of(
	Dir: &std::path::Path,

	Grace: std::time::Duration,

	Max_Records: usize,
) -> Hosted::Cache::Manager::Manager {
	let Limits = Hosted::Cache::Limits::Limits {
		Temp_Grace: Grace,

		Max_Entries: Max_Records,

		Max_Age: None,

		Max_Bytes: None,

		..Hosted::Cache::Limits::Limits::default()
	};

	Hosted::Cache::Manager::Manager::New(
		Dir,
		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(Limits),
	)
}

/// Read the record for `Fingerprint`; missing, stale, malformed or mismatched
/// is `None`.
pub(crate) fn Read(Dir: &std::path::Path, Fingerprint: &str) -> Option<Marker> {
	let Key = Key_Of(Fingerprint)?;

	let Manager = Manager_Of(Dir, std::time::Duration::from_secs(300), 0);

	match Manager.Read::<Marker>(&Key) {
		Hosted::Cache::Manager::Read::Hit(Record) => {
			if Valid(&Record, Fingerprint) {
				Some(Record)
			} else {
				Hosted::Cache::Metrics::Shared().Observe_Corrupt();

				None
			}
		},

		Hosted::Cache::Manager::Read::Corrupt => {
			Hosted::Cache::Metrics::Shared().Observe_Corrupt();

			None
		},

		_ => None,
	}
}

/// Atomically record `Marker` in `Dir` through the shared manager and prune
/// stale temp files older than `Grace`. Returns `(recorded, pruned)`.
pub(crate) fn Write(
	Dir: &std::path::Path,

	Marker: &Marker,

	Grace: std::time::Duration,
) -> (bool, u64) {
	let Some(Key) = Key_Of(&Marker.Fingerprint) else {
		return (false, 0);
	};

	let Manager = Manager_Of(Dir, Grace, 0);

	let Recorded = Manager.Write(&Key, Marker).is_ok();

	(
		Recorded,
		Manager.Collect_Keeping(&Key).Temps_Removed
			+ Hosted::Cache::Object::Sweep_Temps(Dir, Grace)
			+ Hosted::Cache::Object::Sweep_Temps(
				&Dir.join(Hosted::Cache::Object::Directory),
				Grace,
			),
	)
}

/// Take an advisory lease on `Fingerprint`'s slot for the duration of one
/// in-flight hit, repair or capture.
pub(crate) fn Lease(
	Dir: &std::path::Path,

	Fingerprint: &str,

	Grace: std::time::Duration,

	Max_Records: usize,
) -> Option<Hosted::Cache::Lease::Guard> {
	let Key = Key_Of(Fingerprint)?;

	Manager_Of(Dir, Grace, Max_Records).Lease(&Key)
}

/// Keep the `Keep` entry and at most `Max_Records` newest others, delete
/// content-addressed objects no remaining record references once they are older
/// than `Grace`, and return the number of record, object and temp files
/// removed.
pub(crate) fn Collect(
	Dir: &std::path::Path,

	Keep: &str,

	Max_Records: usize,

	Grace: std::time::Duration,
) -> u64 {
	let Manager = Manager_Of(Dir, Grace, Max_Records);

	let Content = |Entries: &[Hosted::Cache::Entry::Entry]| {
		let mut Objects = BBTreeSet::new();

		for Entry in Entries {
			if Entry.Namespace != NAMESPACE {
				continue;
			}

			let Ok(Parsed) =
				serde_json::from_value::<Marker>(Entry.Payload.clone())
			else {
				continue;
			};

			if !Valid(&Parsed, &Entry.Name) {
				continue;
			}

			Objects.insert(Parsed.Manifest.clone());

			for File in &Parsed.Files {
				Objects.insert(File.Digest.clone());
			}
		}

		Hosted::Cache::Collect::Content { Objects, ..Default::default() }
	};

	let Content_Ref: &dyn Fn(
		&[Hosted::Cache::Entry::Entry],
	) -> Hosted::Cache::Collect::Content = &Content;

	let Keep_Key = Key_Of(Keep);

	let Report = Hosted::Cache::Collect::Run(
		&Manager,
		Hosted::Cache::Collect::Options {
			Label: Hosted::Cache::Layout::Kind::Bundle.Directory(),

			Keep: Keep_Key.as_ref(),

			Dead: None,

			Content: Content_Ref,

			Sweep_Objects: true,

			Sweep_Trees: false,
		},
	);

	Report.Pruned
}

use bbtree::unsync::BBTreeSet;
