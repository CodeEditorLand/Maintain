//! # Provenance::Digest::Certificate::Derived_Resolver: the Store::Derived row-digest resolver adapter
//!
//! ## Contract
//!
//! - `Struct<'a>` implements `Hosted::Certificate::Resolver::Resolver` over one read-only
//!   `Store::Derived::Read::Snapshot` (optional) and `Root`:
//!   `Resolve` answers `File`/`Section` rows through
//!   `Section::Digest::Fn(Root, Row.Path, Snapshot)` (derived sections, store
//!   tables, contribution tables and canonical section selectors);
//!   `Resolve_Row` answers KnowledgeDCE composite `Glob` rows from the memoized
//!   `KnowledgeDCE::Digest::Digests_Only` map owned for that certificate and
//!   returns `None` for every other glob; `Owns_Globs` reports whether the
//!   certificate is KnowledgeDCE with declared `Glob` inputs.
//! - `Struct::New(Root, Snapshot)` builds a session-scoped resolver shared by
//!   every row and certificate of one provenance operation; the KnowledgeDCE
//!   map is computed at most once per resolver.
//! - `Owned::For_Certificate(Certificate, Root, Snapshot)` builds the owning
//!   resolver for one certificate (owning `Root`, `Snapshot` and the
//!   KnowledgeDCE map) so `Resolve_Certificate_Row::Fn` can return a
//!   `'static` closure view.
//! - `MUST` preserve every provenance, gate and certificate digest: this module
//!   only selects the owning digest convention; it never re-implements file,
//!   directory, glob, section or certificate hashing.
//!
//! ## Limits
//!
//! - Read-only; opening/owning the derived snapshot and the `Section` codec stay
//!   with `Section::{Open_Derived_Snapshot, Digest}` and `Store::Derived::Read`.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

/// The session-scoped Store::Derived resolver adapter.
pub struct Struct<'a> {
	Root: &'a Path,

	Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Knowledge_DCE: std::sync::OnceLock<Option<BBTreeMap<String, String>>>,
}

impl<'a> Struct<'a> {
	/// Build one resolver over `Root` and one optional derived read snapshot.
	pub fn New(
		Root: &'a Path,

		Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,
	) -> Self {
		Struct { Root, Snapshot, Knowledge_DCE: std::sync::OnceLock::new() }
	}

	/// The root this resolver reads.
	pub fn Root(&self) -> &Path { self.Root }

	/// Whether `Certificate` owns composite KnowledgeDCE `Glob` rows.
	pub fn Uses_Knowledge_DCE(
		Certificate: &Hosted::Derivation::Certificate,
	) -> bool {
		Certificate.Domain == crate::KnowledgeDCE::Contract::Domain_ID
			&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob")
	}

	/// The memoized KnowledgeDCE composite glob digests, when available.
	pub(in crate::Provenance::Digest) fn Knowledge_DCE_Digests(
		&self,
	) -> Option<&BBTreeMap<String, String>> {
		self.Knowledge_DCE
			.get_or_init(|| crate::KnowledgeDCE::Digest::Digests_Only(self.Root).ok())
			.as_ref()
	}

	/// One section selector digest through the Maintain section codec.
	pub fn Section(
		&self,

		Selector: &str,
	) -> Option<Result<(String, u64), String>> {
		crate::Provenance::Digest::Section::Digest::Fn(
			self.Root,
			Selector,
			self.Snapshot,
		)
	}

	/// Resolve one certificate row for a fixed composite-glob ownership flag
	/// (`DCE`).
	pub(in crate::Provenance::Digest) fn Resolve_Certificate(
		&self,

		DCE: bool,

		Row: &Hosted::Certificate::DigestRow,

		Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		if Row.Kind == "Glob" {
			if DCE {
				return self
					.Knowledge_DCE_Digests()?
					.get(&Row.Path)
					.map(|SHA| Ok((SHA.clone(), 0)));
			}

			return None;
		}

		self.Resolve(Row, Root)
	}
}

impl<'a> Hosted::Certificate::Resolver::Resolver for Struct<'a> {
	fn Resolve(
		&self,

		Row: &Hosted::Certificate::DigestRow,

		_Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		if Row.Kind == "File" || Row.Kind == "Section" {
			if let Some(Value) = self.Section(&Row.Path) {
				return Some(Value);
			}
		}

		None
	}

	fn Resolve_Row(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,

		Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		self.Resolve_Certificate(Self::Uses_Knowledge_DCE(Certificate), Row, Root)
	}

	fn Owns_Globs(&self, Certificate: &Hosted::Derivation::Certificate) -> bool {
		Self::Uses_Knowledge_DCE(Certificate)
	}
}

/// Owning resolver view for one certificate (owns root, snapshot and the
/// KnowledgeDCE composite glob digests).
pub struct Owned {
	Root: std::path::PathBuf,

	Snapshot: Option<Store::Derived::Read::Snapshot::ReadSnapshotType>,

	DCE: bool,

	DCE_Digests: Option<BBTreeMap<String, String>>,
}

impl Owned {
	/// Build the owning resolver for `Certificate` over `Root` and one owned
	/// derived snapshot.
	pub fn For_Certificate(
		Certificate: &Hosted::Derivation::Certificate,

		Root: &Path,

		Snapshot: Option<Store::Derived::Read::Snapshot::ReadSnapshotType>,
	) -> Self {
		let DCE = Struct::Uses_Knowledge_DCE(Certificate);

		let DCE_Digests = match DCE {
			true => crate::KnowledgeDCE::Digest::Digests_Only(Root).ok(),

			false => None,
		};

		Owned { Root: Root.to_path_buf(), Snapshot, DCE, DCE_Digests }
	}

	/// Resolve one certificate row: composite globs from the owned KnowledgeDCE
	/// map, `File`/`Section` rows from the owned section codec, everything else
	/// falls through to the canonical `Hosted::Digest::Tree` verifier.
	pub fn Resolve(
		&self,

		Row: &Hosted::Certificate::DigestRow,

		_Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		if Row.Kind == "Glob" {
			if self.DCE {
				return self
					.DCE_Digests
					.as_ref()?
					.get(&Row.Path)
					.map(|SHA| Ok((SHA.clone(), 0)));
			}

			return None;
		}

		if Row.Kind == "File" || Row.Kind == "Section" {
			if let Some(Value) = crate::Provenance::Digest::Section::Digest::Fn(
				&self.Root,
				&Row.Path,
				self.Snapshot.as_ref(),
			) {
				return Some(Value);
			}
		}

		None
	}
}
