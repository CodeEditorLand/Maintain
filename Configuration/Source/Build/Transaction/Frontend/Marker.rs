//! # Build::Transaction::Frontend::Marker: the single frontend-cache record on Hosted::Cache::Manager
//!
//! ## Contract
//!
//! - `Struct` is the typed record: the input fingerprint, the Sky pages content
//!   digest, the materialized frontend metadata digest and the built Sky page
//!   file rows (`Hosted::Stage::Cache::Output`: path relative to
//!   `Element/Sky/Target` and content SHA-256). A `-` value means the
//!   corresponding tree was absent when the record was written; a `-` Sky
//!   digest requires an empty file row list.
//! - `Read(Dir, Fingerprint) -> Option<Marker>`: `Hosted::Cache::Manager::Read`
//!   under namespace `maintain-frontend`, slot `frontend`, producer `FORMAT`
//!   and source `Fingerprint`. Only a hit whose payload has the expected shape
//!   and names the requested fingerprint is returned; missing, stale (another
//!   input fingerprint), corrupt, wrongly typed, or a record whose Sky rows are
//!   empty, unsafe, duplicated, non-canonical or do not hash to the recorded
//!   Sky digest is `None`.
//! - `Write(Dir, Marker, Grace) -> (bool, u64)`: `Manager::Write` atomically
//!   replaces the single slot, then `Manager::Collect_Keeping` sweeps stale
//!   `.land-cache-*` temp files and refuses to evict the just-written slot.
//!   Returns `(recorded, pruned)`; cache I/O never panics.
//! - `Lease(Dir, Fingerprint, Grace) -> Option<Lease::Guard>`: advisory lease
//!   on the single frontend slot for an in-flight hit, Sky restore, repair or
//!   capture so a concurrent collection never evicts the record or its objects
//!   under the run.
//! - `Collect(Dir, Keep, Grace) -> u64`: delegates to the shared
//!   `Hosted::Cache::Collect::Run` policy with the frontend label, the
//!   just-recorded `Keep` slot, a content closure over valid
//!   `maintain-frontend` Sky file digests and object sweep enabled; the manager
//!   limits and canonical Sky object/temp sweep run through that owner and the
//!   report's `Pruned` count is returned.
//!
//! ## Limits
//!
//! - The manager owns the entry layout (`entries/maintain-frontend/...`), the
//!   lock and the temp sweep. The retired `frontend.rec` file is inert and
//!   ignored; unknown files in the cache directory are never touched.
//! - The record is one typed entry (fingerprint, digests and Sky page rows)
//!   with no read-modify-write; concurrent frontend builds each publish a
//!   complete entry and the last rename wins.

/// Marker format version; bump when the record semantics change.
pub(crate) const FORMAT: &str = "land-frontend-cache/3";

/// Cache namespace in `Hosted::Cache::Manager`.
const NAMESPACE: &str = "maintain-frontend";

/// Logical slot name inside the namespace.
const SLOT: &str = "frontend";

/// Prefix of sibling temp files written by the shared manager (test seam).
#[cfg(test)]
pub(crate) const TEMP_PREFIX: &str = Hosted::Cache::Manager::Temp_Prefix;

/// One recorded frontend stage result: the input fingerprint, the Sky pages
/// content digest, the materialized frontend metadata digest and the Sky page
/// file rows backing the Sky digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Marker {
	pub(crate) Fingerprint: String,

	pub(crate) Sky: String,

	pub(crate) Outputs: String,

	pub(crate) Sky_Files: Vec<Hosted::Stage::Cache::Output>,
}

/// A marker value is `-` or a 64-character lower-case hex SHA-256.
fn Is_Value(Value: &str) -> bool {
	Value == "-"
		|| (Value.len() == 64
			&& Value.bytes().all(|Each| {
				Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each)
			}))
}

/// Whether every recorded value has the expected shape and the Sky rows are
/// complete, safe, unique and hash to the recorded Sky digest.
fn Valid(Marker: &Marker) -> bool {
	if !Is_Value(&Marker.Fingerprint)
		|| !Is_Value(&Marker.Sky)
		|| !Is_Value(&Marker.Outputs)
	{
		return false;
	}

	if Marker.Sky == "-" {
		return Marker.Sky_Files.is_empty();
	}

	if Marker.Sky_Files.is_empty() {
		return false;
	}

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Each in &Marker.Sky_Files {
		if Hosted::Stage::Cache::Output_Path(std::path::Path::new(""), &Each.At)
			.is_none()
			|| !Hosted::Digest::Is_Canonical::Fn(&Each.Digest)
			|| !Seen.insert(Each.At.as_str())
		{
			return false;
		}
	}

	super::Sky_Digest::From_Rows(&Marker.Sky_Files) == Marker.Sky
}

/// The manager key for one input fingerprint.
pub(crate) fn Key_Of(Fingerprint: &str) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Family::Build_Frontend_Marker(NAMESPACE, SLOT, FORMAT, Fingerprint)
}

/// The manager for `Dir` under `Grace` with no record count, age or byte cap.
pub(crate) fn Manager_Of(
	Dir: &std::path::Path,

	Grace: std::time::Duration,
) -> Hosted::Cache::Manager::Manager {
	let Limits = Hosted::Cache::Limits::Limits {
		Temp_Grace: Grace,

		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: None,

		..Hosted::Cache::Limits::Limits::default()
	};

	Hosted::Cache::Manager::Manager::New(
		Dir,
		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(Limits),
	)
}

/// Read the record for `Fingerprint` from `Dir`; missing, stale, malformed or
/// wrongly typed is `None`.
pub(crate) fn Read(Dir: &std::path::Path, Fingerprint: &str) -> Option<Marker> {
	let Key = Key_Of(Fingerprint)?;

	let Manager = Manager_Of(Dir, std::time::Duration::from_secs(300));

	match Manager.Read::<Marker>(&Key) {
		Hosted::Cache::Manager::Read::Hit(Record) => {
			if Record.Fingerprint != Fingerprint {
				return None;
			}

			if !Valid(&Record) {
				Hosted::Cache::Metrics::Shared().Observe_Corrupt();

				return None;
			}

			Some(Record)
		},

		Hosted::Cache::Manager::Read::Corrupt => {
			Hosted::Cache::Metrics::Shared().Observe_Corrupt();

			None
		},

		_ => None,
	}
}

/// Atomically record `Marker` in `Dir` through the shared manager, then sweep
/// stale temp files older than `Grace`. Returns `(recorded, pruned)`.
pub(crate) fn Write(
	Dir: &std::path::Path,

	Marker: &Marker,

	Grace: std::time::Duration,
) -> (bool, u64) {
	let Some(Key) = Key_Of(&Marker.Fingerprint) else {
		return (false, 0);
	};

	let Manager = Manager_Of(Dir, Grace);

	let Recorded = Manager.Write(&Key, Marker).is_ok();

	(Recorded, Manager.Collect_Keeping(&Key).Temps_Removed)
}

/// Take an advisory lease on `Fingerprint`'s slot for the duration of one
/// in-flight hit, Sky restore, repair or capture.
pub(crate) fn Lease(
	Dir: &std::path::Path,

	Fingerprint: &str,

	Grace: std::time::Duration,
) -> Option<Hosted::Cache::Lease::Guard> {
	let Key = Key_Of(Fingerprint)?;

	Manager_Of(Dir, Grace).Lease(&Key)
}

/// Keep the `Keep` record, run the manager collection limits, and remove
/// canonical Sky objects no remaining valid `maintain-frontend` record
/// references once older than `Grace`; returns the number of records, temp
/// files and orphan objects removed.
pub(crate) fn Collect(
	Dir: &std::path::Path,

	Keep: &str,

	Grace: std::time::Duration,
) -> u64 {
	let Manager = Manager_Of(Dir, Grace);

	let Content = |Entries: &[Hosted::Cache::Entry::Entry]| {
		let mut Objects = bbtree::unsync::BBTreeSet::new();

		for Entry in Entries {
			if Entry.Namespace != NAMESPACE {
				continue;
			}

			let Ok(Parsed) =
				serde_json::from_value::<Marker>(Entry.Payload.clone())
			else {
				continue;
			};

			if !Valid(&Parsed) {
				continue;
			}

			for Each in &Parsed.Sky_Files {
				if Hosted::Digest::Is_Canonical::Fn(&Each.Digest) {
					Objects.insert(Each.Digest.clone());
				}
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
			Label: Hosted::Cache::Layout::Kind::Frontend.Directory(),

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
