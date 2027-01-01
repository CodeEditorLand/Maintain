//! # Documentation::Render::Gc: bounded GC of per-tree rustdoc cache metadata and publish manifests
//!
//! ## Contract
//!
//! - `Outcome`: pruned crate markers, pruned item-index entries, pruned shared
//!   metadata markers, pruned publish manifests and pruned tree names.
//! - `Fn(LandRoot, Covered) -> ErrorResultType<Outcome>`: for every covered
//!   Element opens its own `Render::Crate::Manager`
//!   (`Documentation/Rust/debug/doc-cache`), evicts crate markers whose crate
//!   target no longer exists or whose marker payload is corrupt, foreign,
//!   identity-mismatched, from a foreign generator, has non-canonical identity
//!   digests, the wrong stage name or invalid outputs (outside the target's
//!   owned doc-tree outputs, duplicated output rows, missing required
//!   crate/shared outputs, missing currently existing owned outputs or
//!   non-canonical output digests), item indexes whose crate target no longer
//!   exists or whose payload is corrupt, foreign, schema-mismatched or has
//!   malformed rows (page paths outside the target's HTML/JSON pages, unsafe
//!   paths including drive/colon, backslash, NUL or traversal segments,
//!   unsorted pages or non-canonical digests), and the shared metadata marker
//!   when the tree has no crate targets or its payload is invalid, then runs
//!   bounded `Hosted::Stage::Cache::Collect` on that manager to sweep
//!   unreferenced content objects; then delegates stale publish manifest
//!   pruning and shared-cache collection to `Publish::Gc::Fn`.
//! - Emits one `Maintain.Documentation.Gc` stage record (Owner `Render/Gc.rs`,
//!   `Changed` when anything was pruned, `Output_Digest` over the pruned
//!   counts) for `Performance::Metrics`.
//!
//! ## Limits
//!
//! - Bounded by each tree's own manager policy and shared cache limits; never
//!   shares a target directory or merges per-Element trees.
//! - A tree whose Cargo.toml is unreadable or malformed is skipped intact so a
//!   transient manifest error never prunes its cache; a readable manifest with
//!   no crate targets prunes crate, item and shared markers as target-less.

/// Result of one rustdoc cache GC pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Stale or invalid crate markers evicted from per-tree crate caches.
	pub Pruned_Crate_Markers: usize,

	/// Stale or invalid item-index entries evicted from per-tree item caches.
	pub Pruned_Item_Markers: usize,

	/// Stale or invalid shared metadata markers evicted from per-tree crate
	/// caches.
	pub Pruned_Shared_Markers: usize,

	/// Stale publish manifests evicted by `Publish::Gc`.
	pub Pruned_Publish_Manifests: usize,

	/// Tree names whose publish manifests were evicted.
	pub Pruned_Trees: Vec<String>,
}

impl Outcome {
	/// Total pruned entries across crate markers, item markers, shared markers
	/// and publish manifests.
	pub fn Pruned(&self) -> usize {
		self.Pruned_Crate_Markers
			+ self.Pruned_Item_Markers
			+ self.Pruned_Shared_Markers
			+ self.Pruned_Publish_Manifests
	}
}

/// Bounded GC of per-tree rustdoc shared metadata/search-index objects and
/// publish manifests.
pub fn Fn(LandRoot: &Path, Covered: &[String]) -> ErrorResultType<Outcome> {
	let (Out, Measured) =
		Hosted::Stage::Measure(|| -> ErrorResultType<Outcome> {
			let mut Out = Outcome::default();

			for Name in Covered {
				if Name == crate::Documentation::Render::Aggregate::Const {
					continue;
				}

				let Element = DocumentationScope {
					Name: Name.clone(),

					Directory: LandRoot.join("Element").join(Name),
				};

				if !Element.Directory.is_dir() {
					continue;
				}

				let Targets = match crate::Documentation::Render::Crate::Targets(
					&Element.Directory,
				) {
					Ok(Targets) => Targets,

					Err(_) => continue,
				};

				let Manager =
					crate::Documentation::Render::Crate::Manager(&Element);

				let Shared_Name = format!(
					"{}.{}",
					Element.Name,
					crate::Documentation::Render::Crate::Shared_Suffix,
				);

				let Keep_Shared = !Targets.is_empty();

				for Entry in Manager.Entries() {
					let Is_Item =
						Entry.Namespace == "maintain-documentation-item";

					if Entry.Namespace != "maintain-documentation-crate"
						&& !Is_Item
					{
						continue;
					}

					let Is_Shared = !Is_Item && Entry.Name == Shared_Name;

					let Target_Name =
						Entry.Name.strip_prefix(&format!("{}.", Element.Name));

					let Matches_Target = Target_Name
						.map(|Rest| {
							Targets.iter().any(|Crate| Crate.Name == Rest)
						})
						.unwrap_or(false);

					// Exact shared-name match only: a crate target whose name
					// starts with `shared` (for example `shared_core`) is still
					// a crate.
					let Is_Crate = !Is_Item && !Is_Shared && Matches_Target;

					let Marker_Valid =
						!Is_Item
							&& (Is_Crate || Is_Shared)
							&& serde_json::from_value::<
								Hosted::Stage::Cache::Marker,
							>(
								Entry.Payload.clone()
							)
							.ok()
							.is_some_and(
								|Marker| {
									Valid_Stage_Marker(
										LandRoot, &Element, &Entry, &Marker,
										&Targets,
									)
								},
							);

					let Is_Known_Item = Is_Item
						&& Matches_Target
						&& Target_Name.is_some_and(|Name| {
							serde_json::from_value::<
								crate::Documentation::Render::Item::Index,
							>(Entry.Payload.clone())
							.ok()
							.is_some_and(|Index| {
								crate::Documentation::Render::Item::Valid_Index(
									&Element.Name,
									Name,
									&Index,
								)
							})
						});

					if (Is_Crate && Marker_Valid)
						|| Is_Known_Item
						|| (Is_Shared && Keep_Shared && Marker_Valid)
					{
						continue;
					}

					let Ok(Key) = Hosted::Cache::Key::Key::Of(
						&Entry.Namespace,
						&Entry.Name,
						&Entry.Producer,
						&Entry.Source,
					) else {
						continue;
					};

					if matches!(
						Manager.Evict(&Key),
						Hosted::Cache::Manager::Evict::Removed
					) {
						if Is_Item {
							Out.Pruned_Item_Markers += 1;
						} else if Is_Shared {
							Out.Pruned_Shared_Markers += 1;
						} else {
							Out.Pruned_Crate_Markers += 1;
						}

						let Detail = Hosted::Stage::Detail::New(
							Hosted::Stage::Cache_Status::Miss,
							Hosted::Stage::Why_Rebuilt::Output_Changed,
						)
						.With_Changed(true)
						.With_Success(true);

						let _ = ::Generator::Stage::Record(
							"Maintain.Documentation.Gc.Pruned",
							"Element/Maintain/Configuration/Source/Documentation/Render/Gc.rs",
							Hosted::Stage::Measured::default(),
							Detail,
						);
					}
				}

				let _ = Hosted::Stage::Cache::Collect(&Manager, None);
			}

			let Publish =
				crate::Documentation::Publish::Gc::Fn(LandRoot, Covered);

			Out.Pruned_Publish_Manifests = Publish.Pruned_Manifests;

			Out.Pruned_Trees = Publish.Pruned_Trees;

			Ok(Out)
		});

	if let Ok(Each) = &Out {
		let Counts = format!(
			"crate={};item={};shared={};publish={}",
			Each.Pruned_Crate_Markers,
			Each.Pruned_Item_Markers,
			Each.Pruned_Shared_Markers,
			Each.Pruned_Publish_Manifests,
		);

		let Digest = Hosted::Digest::Bytes::Fn(Counts.as_bytes());

		let mut Detail = Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Uncached,
			Hosted::Stage::Why_Rebuilt::Always_Run,
		)
		.With_Changed(Each.Pruned() > 0)
		.With_Success(true)
		.With_Output(Digest.as_str());

		let _ = ::Generator::Stage::Record(
			"Maintain.Documentation.Gc",
			"Element/Maintain/Configuration/Source/Documentation/Render/Gc.rs",
			Measured,
			Detail,
		);
	}

	Out
}

/// Whether one crate or shared stage marker decodes as a complete marker for
/// this entry's identity, current generator, expected stage name and outputs
/// under this Element's doc tree with required and currently existing outputs,
/// unique rows and canonical digests.
fn Valid_Stage_Marker(
	LandRoot: &Path,

	Element: &DocumentationScope,

	Entry: &Hosted::Cache::Entry::Entry,

	Marker: &Hosted::Stage::Cache::Marker,

	Targets: &[crate::Documentation::Render::Crate::Target],
) -> bool {
	let Doc_Prefix = format!(
		"{}/{}/doc/",
		crate::Documentation::Render::Crate::Element_Prefix(LandRoot, Element),
		::DocumentationCore::Tree::Path,
	);

	let Identity = Hosted::Stage::Cache::Identity::New(
		&Entry.Namespace,
		&Entry.Name,
		&Marker.Generator,
	)
	.With_Input(&Marker.Input_Digest)
	.With_Configuration(&Marker.Configuration_Digest);

	let Ok(Key) = Identity.Key() else {
		return false;
	};

	let Required = crate::Documentation::Render::Crate::Required_Outputs(
		LandRoot,
		Element,
		&Entry.Name,
	);

	let Existing = crate::Documentation::Render::Crate::Existing_Outputs(
		LandRoot,
		Element,
		&Entry.Name,
		&Targets,
	);

	Marker.Matches(&Identity)
		&& Marker.Generator == crate::Documentation::Render::Crate::Generator
		&& Hosted::Digest::Is_Canonical::Fn(&Marker.Input_Digest)
		&& Hosted::Digest::Is_Canonical::Fn(&Marker.Configuration_Digest)
		&& Marker.Stage
			== format!("Maintain.Documentation.Crate.{}", Entry.Name)
		&& Key.Producer == Entry.Producer
		&& Key.Source == Entry.Source
		&& !Marker.Outputs.is_empty()
		&& Marker.Output_Digest
			== Hosted::Stage::Cache::Digest_Outputs(&Marker.Outputs)
		&& Marker.Outputs.iter().all(|Each| {
			let Path_Valid = !Each.At.is_empty()
				&& !Each.At.starts_with('/')
				&& !Each.At.contains('\\')
				&& !Each.At.contains(':')
				&& !Each.At.contains('\0')
				&& Each.At.split('/').all(|Part| {
					!Part.is_empty() && Part != "." && Part != ".."
				})
				&& Each.At.starts_with(Doc_Prefix.as_str());

			Path_Valid
				&& Hosted::Digest::Is_Canonical::Fn(&Each.Digest)
				&& crate::Documentation::Render::Crate::Output_Owned(
					LandRoot,
					Element,
					&Entry.Name,
					&Each.At,
				)
		})
		&& {
			let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

			Marker.Outputs.iter().all(|Each| Seen.insert(Each.At.as_str()))
		}
		&& !Required.is_empty()
		&& Required
			.iter()
			.all(|At| Marker.Outputs.iter().any(|Each| &Each.At == At))
		&& Existing
			.iter()
			.all(|At| Marker.Outputs.iter().any(|Each| &Each.At == At))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::DocumentationCore::Scope::DocumentationScope;
use bbtree::unsync::BBTreeSet;
