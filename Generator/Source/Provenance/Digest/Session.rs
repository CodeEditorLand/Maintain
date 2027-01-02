//! # Provenance::Digest::Session: one run's memoized provenance digest session

/// One run's memoized provenance digest session.
///
/// A session computes each declared input, output, section, file, directory,
/// glob and certificate row digest at most once, so the manifest build,
/// certificate freshness check and manifest comparison of one provenance
/// operation share one walk of the tree and one read of each derived section.
/// A session is scoped to one read-only operation over one `Store::Derived`
/// snapshot: its own maps persist nothing, so a changed byte is always
/// observed by the next session. File digests delegate to the persistent
/// metadata-validated `Hosted::Derivation::Incremental::File_Digest_With`
/// owner rooted at the shared scan-cache family directory when the shared
/// cache is enabled (the stamp validates every reuse), and the session binds
/// the shared `Hosted::Scan` persistent cache so directory manifests and
/// parsed metadata reuse across runs. Mutex-backed maps keep the session
/// `Sync` for the bounded parallel manifest and check pools.
pub struct Struct<'a> {
	Root: &'a Path,

	Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Persistent: Option<Hosted::Derivation::Incremental::Policy>,

	Inputs: std::sync::Mutex<
		BBTreeMap<
			String,
			ModelDigest_RowRow,
		>,
	>,

	Outputs: std::sync::Mutex<
		BBTreeMap<
			String,
			ModelDigest_RowRow,
		>,
	>,

	Files: std::sync::Mutex<
		BBTreeMap<String, Option<(String, u64)>>,
	>,

	Directories: std::sync::Mutex<
		BBTreeMap<String, Option<(String, u64)>>,
	>,

	Globs: std::sync::Mutex<
		BBTreeMap<String, Option<(String, u64)>>,
	>,

	Sections: std::sync::Mutex<
		BBTreeMap<
			String,
			Option<Result<(String, u64), String>>,
		>,
	>,

	Certificate_Rows: std::sync::Mutex<
		BBTreeMap<
			String,
			Option<Result<(String, u64), String>>,
		>,
	>,

	Knowledge_DCE: std::sync::OnceLock<Option<BBTreeMap<String, String>>>,
}

pub mod Certificate;

pub mod Certificate_Row_Path;

pub mod Declared;

pub mod Digests;

pub mod Lock;

pub mod New;

pub mod Root;

use bbtree::unsync::BBTreeMap;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
