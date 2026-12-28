//! # Build::Transaction::Frontend::Marker: the single frontend-cache record on Hosted::Cache::Manager
//!
//! ## Contract
//!
//! - `Struct` is the typed record: the input fingerprint, the Sky pages content
//!   digest and the materialized frontend metadata digest. A `-` value means
//!   the corresponding tree was absent when the record was written.
//! - `Read(Dir, Fingerprint) -> Option<Marker>`: `Hosted::Cache::Manager::Read`
//!   under namespace `maintain-frontend`, slot `frontend`, producer `FORMAT`
//!   and source `Fingerprint`. Only a hit whose payload has the expected shape
//!   and names the requested fingerprint is returned; missing, stale (another
//!   input fingerprint), corrupt or wrongly typed is `None`.
//! - `Write(Dir, Marker, Grace) -> (bool, u64)`: `Manager::Write` atomically
//!   replaces the single slot, then `Manager::Collect_Keeping` sweeps stale
//!   `.land-cache-*` temp files and refuses to evict the just-written slot.
//!   Returns `(recorded, pruned)`; cache I/O never panics.
//!
//! ## Limits
//!
//! - The manager owns the entry layout (`entries/maintain-frontend/...`), the
//!   lock and the temp sweep. The retired `frontend.rec` file is inert and
//!   ignored; unknown files in the cache directory are never touched.
//! - The record is one small typed entry with no read-modify-write; concurrent
//!   frontend builds each publish a complete entry and the last rename wins.

/// Marker format version; bump when the record semantics change.
pub(crate) const FORMAT:&str = "land-frontend-cache/2";

/// Cache namespace in `Hosted::Cache::Manager`.
const NAMESPACE:&str = "maintain-frontend";

/// Logical slot name inside the namespace.
const SLOT:&str = "frontend";

/// Prefix of sibling temp files written by the shared manager (test seam).
#[cfg(test)]
pub(crate) const TEMP_PREFIX:&str = Hosted::Cache::Manager::Temp_Prefix;

/// One recorded frontend stage result: the input fingerprint, the Sky pages
/// content digest and the materialized frontend metadata digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Marker {

	pub(crate) Fingerprint:String,

	pub(crate) Sky:String,

	pub(crate) Outputs:String,
}

/// A marker value is `-` or a 64-character lower-case hex SHA-256.
fn Is_Value(Value:&str) -> bool {

	Value == "-"
		|| (Value.len() == 64
			&& Value.bytes().all(|Each| {
				Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each)
			}))
}

/// Whether every recorded value has the expected shape.
fn Valid(Marker:&Marker) -> bool {

	Is_Value(&Marker.Fingerprint)

		&& Is_Value(&Marker.Sky)

		&& Is_Value(&Marker.Outputs)
}

/// The manager key for one input fingerprint.
pub(crate) fn Key_Of(Fingerprint:&str) -> Option<Hosted::Cache::Key::Key> {

	Hosted::Cache::Key::Key::Of(NAMESPACE, SLOT, FORMAT, Fingerprint).ok()
}

/// The manager for `Dir` under `Grace` with no record count, age or byte cap.
pub(crate) fn Manager_Of(
	Dir:&std::path::Path,

	Grace:std::time::Duration,
) -> Hosted::Cache::Manager::Manager {

	let Limits = Hosted::Cache::Limits {
		Temp_Grace:Grace,

		Max_Entries:0,

		Max_Age:None,

		Max_Bytes:None,

		..Hosted::Cache::Limits::default()
	};

	Hosted::Cache::Manager::Manager::New(
		Dir,

		Hosted::Cache::Policy::Struct::Persistent().With_Limits(Limits),
	)
}

/// Read the record for `Fingerprint` from `Dir`; missing, stale, malformed or
/// wrongly typed is `None`.
pub(crate) fn Read(Dir:&std::path::Path, Fingerprint:&str) -> Option<Marker> {

	let Key = Key_Of(Fingerprint)?;

	let Manager = Manager_Of(Dir, std::time::Duration::from_secs(300));

	match Manager.Read::<Marker>(&Key) {
		Hosted::Cache::Manager::Read::Hit(Record) => {
			if Record.Fingerprint != Fingerprint || !Valid(&Record) {
				return None;
			}

			Some(Record)
		},

		_ => None,
	}
}

/// Atomically record `Marker` in `Dir` through the shared manager, then sweep
/// stale temp files older than `Grace`. Returns `(recorded, pruned)`.
pub(crate) fn Write(
	Dir:&std::path::Path,

	Marker:&Marker,

	Grace:std::time::Duration,
) -> (bool, u64) {

	let Some(Key) = Key_Of(&Marker.Fingerprint) else {
		return (false, 0);
	};

	let Manager = Manager_Of(Dir, Grace);

	let Recorded = Manager.Write(&Key, Marker).is_ok();

	let Pruned = Manager.Collect_Keeping(&Key).Temps_Removed;

	(Recorded, Pruned)
}
