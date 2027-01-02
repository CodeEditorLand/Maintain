//! # Provenance::Merkle: content-addressed Merkle digest tree over provenance rows
//!
//! ## Contract
//!
//! - `Leaf(&Digest_Row)`: one canonical SHA-256 leaf digest over a row's path,
//!   kind, recorded or current SHA-256, byte count and policy.
//! - `Section(&[Digest_Row])`: Merkle root over the sorted leaf digests of one
//!   input or output section; order-independent for a row set.
//! - `Subtrees(&[Digest_Row])`: sorted `(subtree-name, Merkle-root)` rows
//!   grouped by the first forward-slashed path segment, so an unchanged subtree
//!   keeps its exact node digest when a sibling subtree changes.
//! - `Root(&[Digest_Row])`: Merkle root over the sorted subtree roots.
//! - `Changed_Subtrees(Recorded, Current)`: the subtree names whose recorded
//!   and current roots differ, including subtrees present on only one side;
//!   this is the Merkle form of a full per-row comparison.
//! - Bounded content-addressed node cache: maps the semantic content key (the
//!   sorted child digests) to the node digest, so an unchanged section or
//!   subtree digest is reused without re-folding it. The process-local memo is
//!   backed by one advisory persistent entry in the shared
//!   `Hosted::Scan::Cache` manager (namespace `provenance-merkle`, keyed by the
//!   same semantic content key) when the shared cache is enabled and bound, so
//!   an unchanged subtree root is reused across runs; a missing, stale or
//!   corrupt record is a miss and the pure fold recomputes.
//! - `From_Certificate_Row`: projects one certificate digest row into the
//!   provenance row shape so certificate and manifest sections share one leaf
//!   encoding.
//! - `MUST` preserve every certificate, manifest and artifact digest: Merkle
//!   digests are additional verification identities and are never written into
//!   a certificate, manifest or generated artifact.
//! - `MUST` be deterministic: identical row sets produce identical digests
//!   regardless of insertion order, worker count or process state.
//!
//! ## Limits
//!
//! - Leaf freshness is delegated to `Digest::Declared::{Input_With,Output_With}::Fn` and
//!   `Hosted::Digest::Tree`; this module only folds already-computed row
//!   digests and never re-implements file, tree, glob or section hashing.
//! - The node cache is an advisory bounded memo: a miss recomputes the same
//!   pure fold, so eviction, corruption or a disabled cache never changes a
//!   digest.

type Digest_Row = super::Model::Digest_Row::ModelDigest_RowRow;

/// Schema tag folded into one Merkle leaf digest.
pub const Leaf_Schema: &str = "land.provenance-merkle-leaf/1";

/// Schema tag folded into one Merkle node digest.
pub const Node_Schema: &str = "land.provenance-merkle-node/1";

/// Schema tag folded into one content-addressed node cache key.
pub const Key_Schema: &str = "land.provenance-merkle-key/1";

/// Maximum content-addressed node digests kept in the process-local memo.
const NODE_CACHE_BOUND: usize = 8192;

/// Shared-cache namespace of persistent Merkle node digests (owned by
/// `Hosted::Cache::Family`).
pub const Persistent_Namespace: &str = Hosted::Cache::Family::MERKLE_NAMESPACE;

/// Producer identity of a persistent Merkle node digest (owned by
/// `Hosted::Cache::Family`).
pub const Persistent_Producer: &str = Hosted::Cache::Family::MERKLE_NODE_SCHEMA;

struct Node_Memo {
	Count: usize,

	Entries: bbtree::unsync::BBTreeMap<String, String>,
}

fn Lock<T>(Value: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// Drop the process-local node memo; persistent records stay advisory and are
/// re-consulted on the next fold.
pub fn Clear() {
	let mut Cache = Lock(Memo());

	Cache.Entries.clear();

	Cache.Count = 0;
}

fn Persistent_Key(Content: &str) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Family::Merkle_Node(Content).ok()
}

fn Memo() -> &'static std::sync::Mutex<Node_Memo> {
	static MEMO: std::sync::OnceLock<std::sync::Mutex<Node_Memo>> =
		std::sync::OnceLock::new();

	MEMO.get_or_init(|| {
		std::sync::Mutex::new(Node_Memo {
			Count: 0,

			Entries: bbtree::unsync::BBTreeMap::new(),
		})
	})
}

/// Canonical leaf digest of one recorded or current digest row.
pub fn Leaf(Row: &Digest_Row) -> String {
	let Bytes = Row.Bytes.to_string();

	Hosted::Digest::Parts::Fn(&[
		Leaf_Schema,
		Row.Path.as_str(),
		Row.Kind.as_str(),
		Row.SHA256.as_str(),
		Bytes.as_str(),
		Row.Policy.as_str(),
	])
}

fn Node(Scope: &str, Children: &[String]) -> String {
	let mut Key_Parts: Vec<&str> = Vec::with_capacity(Children.len() + 2);

	Key_Parts.push(Key_Schema);

	Key_Parts.push(Scope);

	for Child in Children {
		Key_Parts.push(Child.as_str());
	}

	let Key = Hosted::Digest::Parts::Fn(&Key_Parts);

	{
		let Cache = Lock(Memo());

		if let Some(Found) = Cache.Entries.get(&Key) {
			return Found.clone();
		}
	}

	// Cross-run reuse: the semantic content key names one advisory persistent
	// record in the shared scan-cache manager when the shared cache is enabled
	// and bound. A missing, stale or corrupt record is a miss.
	if Hosted::Cache::Enabled::Fn() {
		if let (Some(Object), Some(Manager)) =
			(Persistent_Key(&Key), Hosted::Scan::Cache::Persistent())
		{
			if let Hosted::Cache::Manager::Read::Hit(Digest) =
				Manager.Read::<String>(&Object)
			{
				{
					let mut Cache = Lock(Memo());

					if Cache.Count >= NODE_CACHE_BOUND {
						Cache.Entries.clear();

						Cache.Count = 0;
					}

					if Cache
						.Entries
						.insert(Key.clone(), Digest.clone())
						.is_none()
					{
						Cache.Count += 1;
					}
				}

				return Digest;
			}
		}
	}

	let mut Parts: Vec<&str> = Vec::with_capacity(Children.len() + 2);

	Parts.push(Node_Schema);

	Parts.push(Scope);

	for Child in Children {
		Parts.push(Child.as_str());
	}

	let Digest = Hosted::Digest::Parts::Fn(&Parts);

	if Hosted::Cache::Enabled::Fn() {
		if let (Some(Object), Some(Manager)) =
			(Persistent_Key(&Key), Hosted::Scan::Cache::Persistent())
		{
			let _ = Manager.Write(&Object, &Digest);
		}
	}

	{
		let mut Cache = Lock(Memo());

		if Cache.Count >= NODE_CACHE_BOUND {
			Cache.Entries.clear();

			Cache.Count = 0;
		}

		if Cache.Entries.insert(Key, Digest.clone()).is_none() {
			Cache.Count += 1;
		}
	}

	Digest
}

/// Sorted leaf digests of one row set.
fn Leaves(Rows: &[Digest_Row]) -> Vec<String> {
	let mut Out: Vec<String> = Rows.iter().map(Leaf).collect();

	Out.sort();

	Out
}

/// Merkle root over one input or output section's row set.
pub fn Section(Rows: &[Digest_Row]) -> String { Node("section", &Leaves(Rows)) }

/// Top-level path subtree name of one row path: the first forward-slashed
/// segment, or the whole path when it has none.
fn Subtree_Name(Path: &str) -> &str {
	match Path.split_once('/') {
		Some((Head, _)) => Head,

		None => Path,
	}
}

/// Sorted `(subtree-name, Merkle-root)` rows of one row set, grouped by the
/// first path segment.
pub fn Subtrees(Rows: &[Digest_Row]) -> Vec<(String, String)> {
	let mut Groups: BBTreeMap<String, Vec<Digest_Row>> = BBTreeMap::new();

	for Row in Rows {
		Groups
			.entry(Subtree_Name(&Row.Path).to_string())
			.or_default()
			.push(Row.clone());
	}

	Groups
		.into_iter()
		.map(|(Name, Group)| {
			let Root = Section(&Group);

			(Name, Root)
		})
		.collect()
}

/// Merkle root over one row set's top-level path subtrees.
pub fn Root(Rows: &[Digest_Row]) -> String {
	let Children: Vec<String> = Subtrees(Rows)
		.into_iter()
		.map(|(Name, Root)| format!("{Name}\t{Root}"))
		.collect();

	Node("root", &Children)
}

/// Subtree names whose recorded and current roots differ, in sorted order;
/// subtrees present on only one side are included.
pub fn Changed_Subtrees(
	Recorded: &[Digest_Row],

	Current: &[Digest_Row],
) -> Vec<String> {
	let Left: BBTreeMap<String, String> =
		Subtrees(Recorded).into_iter().collect();

	let Right: BBTreeMap<String, String> =
		Subtrees(Current).into_iter().collect();

	let mut Names: Vec<String> =
		Left.keys().chain(Right.keys()).cloned().collect();

	Names.sort();

	Names.dedup();

	Names.into_iter().filter(|Name| Left.get(Name) != Right.get(Name)).collect()
}

/// Project one certificate digest row into the provenance row shape.
pub fn From_Certificate_Row(
	Row: &Hosted::Certificate::DigestRow,
) -> Digest_Row {
	Digest_Row {
		Path: Row.Path.clone(),

		Kind: Row.Kind.clone(),

		SHA256: Row.SHA256.clone(),

		Bytes: Row.Bytes,

		Policy: Row.Policy.clone(),
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Row(Path: &str, SHA: &str, Bytes: u64) -> Digest_Row {
		Digest_Row {
			Path: Path.to_string(),

			Kind: String::from("File"),

			SHA256: SHA.to_string(),

			Bytes,

			Policy: String::new(),
		}
	}

	fn Sample() -> Vec<Digest_Row> {
		vec![
			Row("Element/A/One.rs", "aa", 1),
			Row("Element/B/Two.rs", "bb", 2),
			Row("Substrate/C/One.rs", "cc", 3),
			Row("Target/Plan.json", "dd", 4),
		]
	}

	/// Independent full verification: two row sets are equal iff every
	/// canonical row appears with the same multiplicity.
	fn Full_Equal(Left: &[Digest_Row], Right: &[Digest_Row]) -> bool {
		let Canon = |Rows: &[Digest_Row]| {
			let mut Out: Vec<String> = Rows
				.iter()
				.map(|Each| {
					format!(
						"{}\t{}\t{}\t{}\t{}",
						Each.Path,
						Each.Kind,
						Each.SHA256,
						Each.Bytes,
						Each.Policy
					)
				})
				.collect();

			Out.sort();

			Out
		};

		Canon(Left) == Canon(Right)
	}

	fn Subtree_Root(Rows: &[Digest_Row], Name: &str) -> Option<String> {
		Subtrees(Rows)
			.into_iter()
			.find(|(Each, _)| Each == Name)
			.map(|(_, Root)| Root)
	}

	#[test]
	fn UnchangedSubtreeKeepsItsRootAndIsNotReportedChanged() {
		let Recorded = Sample();

		let Current = Recorded.clone();

		assert_eq!(Root(&Recorded), Root(&Current));

		assert_eq!(Subtrees(&Recorded), Subtrees(&Current));

		assert!(Changed_Subtrees(&Recorded, &Current).is_empty());

		assert_eq!(Section(&Recorded), Section(&Current));

		// Row order is not part of the semantic content.
		let mut Shuffled = Current.clone();

		Shuffled.reverse();

		assert_eq!(Root(&Recorded), Root(&Shuffled));
	}

	#[test]
	fn ChangedSubtreeRecomputesOnlyThatSubtree() {
		let Recorded = Sample();

		let mut Current = Recorded.clone();

		Current[2].SHA256 = String::from("changed");

		assert_ne!(Root(&Recorded), Root(&Current));

		assert_eq!(
			Changed_Subtrees(&Recorded, &Current),
			vec![String::from("Substrate")]
		);

		assert_ne!(
			Subtree_Root(&Recorded, "Substrate"),
			Subtree_Root(&Current, "Substrate")
		);

		// The sibling subtrees keep their exact node digests.
		assert_eq!(
			Subtree_Root(&Recorded, "Element"),
			Subtree_Root(&Current, "Element")
		);

		assert_eq!(
			Subtree_Root(&Recorded, "Target"),
			Subtree_Root(&Current, "Target")
		);
	}

	#[test]
	fn RemovedAndAddedSubtreesAreReportedChanged() {
		let Recorded = Sample();

		let mut Removed = Recorded.clone();

		Removed.retain(|Each| !Each.Path.starts_with("Substrate/"));

		assert_ne!(Root(&Recorded), Root(&Removed));

		assert_eq!(
			Changed_Subtrees(&Recorded, &Removed),
			vec![String::from("Substrate")]
		);

		assert_eq!(Subtree_Root(&Removed, "Substrate"), None);

		// Removing one row of a two-row subtree keeps the other subtrees.
		let mut Partial = Recorded.clone();

		Partial.retain(|Each| Each.Path != "Element/A/One.rs");

		assert_eq!(
			Changed_Subtrees(&Recorded, &Partial),
			vec![String::from("Element")]
		);

		let mut Added = Recorded.clone();

		Added.push(Row("Common/New.rs", "ee", 5));

		assert_eq!(
			Changed_Subtrees(&Recorded, &Added),
			vec![String::from("Common")]
		);
	}

	#[test]
	fn MerkleRootEqualityMatchesFullRowVerification() {
		let Base = Sample();

		let Mutations: Vec<Vec<Digest_Row>> = vec![
			Base.clone(),
			{
				let mut Rows = Base.clone();

				Rows[0].SHA256 = String::from("changed");

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows[0].Kind = String::from("Directory");

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows[0].Bytes = 99;

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows[0].Policy = String::from("BuildOnly");

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows[0].Path = String::from("Element/A/Renamed.rs");

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows.pop();

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows.push(Row("Common/New.rs", "ee", 5));

				Rows
			},
			{
				let mut Rows = Base.clone();

				Rows.reverse();

				Rows
			},
		];

		for Other in &Mutations {
			assert_eq!(Root(&Base) == Root(Other), Full_Equal(&Base, Other));

			assert_eq!(
				Section(&Base) == Section(Other),
				Full_Equal(&Base, Other)
			);

			assert_eq!(
				Changed_Subtrees(&Base, Other).is_empty(),
				Full_Equal(&Base, Other)
			);
		}
	}

	#[test]
	fn NodeCacheClearKeepsExactSemanticDigests() {
		let Rows = Sample();

		let First = Root(&Rows);

		let Section = Section(&Rows);

		Clear();

		assert_eq!(First, Root(&Rows));

		assert_eq!(Section, Section(&Rows));

		// Changing one row still changes the root after a cache clear.
		let mut Changed = Rows.clone();

		Changed[0].SHA256 = String::from("changed");

		assert_ne!(First, Root(&Changed));
	}

	#[test]
	fn CertificateRowProjectsIntoTheSharedLeafShape() {
		let Cert = Hosted::Certificate::DigestRow {
			Path: String::from("Inputs/One.txt"),

			Kind: String::from("File"),

			SHA256: String::from("aa"),

			Bytes: 3,

			Policy: String::from("CheckedIn"),
		};

		let Row = From_Certificate_Row(&Cert);

		assert_eq!(Row.Path, Cert.Path);

		assert_eq!(Row.Kind, Cert.Kind);

		assert_eq!(Row.SHA256, Cert.SHA256);

		assert_eq!(Row.Bytes, Cert.Bytes);

		assert_eq!(Row.Policy, Cert.Policy);

		assert_eq!(Leaf(&Row), Leaf(&From_Certificate_Row(&Cert)));
	}
}

use bbtree::unsync::BBTreeMap;
