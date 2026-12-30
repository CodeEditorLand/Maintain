//! # Documentation::Render::Gc: bounded GC of per-tree rustdoc cache metadata and publish manifests
//!
//! ## Contract
//!
//! - `Outcome`: pruned crate markers, pruned shared metadata markers, pruned
//!   publish manifests and pruned tree names.
//! - `Fn(LandRoot, Covered) -> Type<Outcome>`: for every covered Element opens
//!   its own `Render::Crate::Manager` (`Documentation/Rust/debug/doc-cache`),
//!   evicts crate markers whose crate target no longer exists and the shared
//!   metadata marker when the tree has no crate targets, then runs bounded
//!   `Hosted::Stage::Cache::Collect` on that manager to sweep unreferenced
//!   shared metadata/search-index objects; then delegates stale publish
//!   manifest pruning and shared-cache collection to `Publish::Gc::Fn`.
//! - Emits one `Maintain.Documentation.Gc` stage record (Owner `Render/Gc.rs`,
//!   `Changed` when anything was pruned, `Output_Digest` over the pruned
//!   counts) for `Performance::Metrics`.
//!
//! ## Limits
//!
//! - Bounded by each tree's own manager policy and shared cache limits; never
//!   shares a target directory or merges per-Element trees.

/// Result of one rustdoc cache GC pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Stale crate markers evicted from per-tree crate caches.
	pub Pruned_Crate_Markers:usize,

	/// Stale shared metadata markers evicted from per-tree crate caches.
	pub Pruned_Shared_Markers:usize,

	/// Stale publish manifests evicted by `Publish::Gc`.
	pub Pruned_Publish_Manifests:usize,

	/// Tree names whose publish manifests were evicted.
	pub Pruned_Trees:Vec<String>,
}

impl Outcome {
	/// Total pruned entries across crate markers, shared markers and manifests.
	pub fn Pruned(&self) -> usize {
		self.Pruned_Crate_Markers
			+ self.Pruned_Shared_Markers
			+ self.Pruned_Publish_Manifests
	}
}

/// Bounded GC of per-tree rustdoc shared metadata/search-index objects and publish manifests.
pub fn Fn(LandRoot:&Path, Covered:&[String]) -> Type<Outcome> {
	let (Out, Measured) = Hosted::Stage::Measure(|| -> Type<Outcome> {
		let mut Out = Outcome::default();

		for Name in Covered {
			if Name == crate::Documentation::Render::Aggregate::Const {
				continue;
			}

			let Element = Scope::Struct {
				Name:Name.clone(),

				Directory:LandRoot.join("Element").join(Name),
			};

			if !Element.Directory.is_dir() {
				continue;
			}

			let Targets = crate::Documentation::Render::Crate::Targets(&Element.Directory)
				.unwrap_or_default();

			let Manager = crate::Documentation::Render::Crate::Manager(&Element);

			let Shared_Name = format!("{}.shared", Element.Name);

			let Keep_Shared = !Targets.is_empty();

			for Entry in Manager.Entries() {
				if Entry.Namespace != "maintain-documentation-crate" {
					continue;
				}

				let Is_Shared = Entry.Name == Shared_Name;

				let Is_Crate = Entry
					.Name
					.strip_prefix(&format!("{}.shared", Element.Name))
					.map(|_| false)
					.unwrap_or_else(|| {
						Entry
							.Name
							.strip_prefix(&format!("{}.", Element.Name))
							.map(|Rest| {
								Targets.iter().any(|Crate| Crate.Name == Rest)
							})
							.unwrap_or(false)
					});

				if Is_Crate || (Is_Shared && Keep_Shared) {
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
					if Is_Shared {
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

		let Publish = crate::Documentation::Publish::Gc::Fn(LandRoot, Covered);

		Out.Pruned_Publish_Manifests = Publish.Pruned_Manifests;

		Out.Pruned_Trees = Publish.Pruned_Trees;

		Ok(Out)
	});

	if let Ok(Each) = &Out {
		let Counts = format!(
			"crate={};shared={};publish={}",
			Each.Pruned_Crate_Markers,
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

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;

use crate::Documentation::Scope;
