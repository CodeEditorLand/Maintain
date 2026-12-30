//! # Documentation::Publish::Gc: bounded GC of recorded publish manifests and cache objects
//!
//! ## Contract
//!
//! - `Outcome`: `Pruned_Manifests` and `Pruned_Trees` removed in this pass.
//! - `Fn(LandRoot, Covered) -> Outcome`: walks the publish namespace in the
//!   shared `Hosted::Stage::Cache::Manager_Of(LandRoot)`; evicts entries whose
//!   tree is no longer in `Covered` or whose payload is corrupt/foreign/for
//!   another tree, whose payload `Cache_Key` disagrees with its entry source, or
//!   whose entry producer disagrees with the manifest schema producer (including
//!   legacy manifests missing the current manifest shape), then runs the shared
//!   bounded `Hosted::Stage::Cache::Collect` to collect
//!   expired/over-cap entries and unreferenced content objects.
//!
//! ## Limits
//!
//! - Bounded by the shared cache manager limits and leases; only the
//!   `maintain-documentation-publish` namespace is evicted by tree name.

/// Result of one publish-manifest GC pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Publish manifests evicted in this pass.
	pub Pruned_Manifests:usize,

	/// Tree names whose publish manifests were evicted.
	pub Pruned_Trees:Vec<String>,
}

/// Bounded GC of recorded publish manifests and shared cache objects.
pub fn Fn(LandRoot:&Path, Covered:&[String]) -> Outcome {
	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	let mut Removed = Outcome::default();

	for Entry in Manager.Entries() {
		if Entry.Namespace != super::Cache::Namespace {
			continue;
		}

		let Known = Covered.iter().any(|Each| Each == &Entry.Name);

		let Decoded = serde_json::from_value::<super::Manifest::Struct>(
			Entry.Payload.clone(),
		)
		.ok()
		.filter(|Manifest| {
			Manifest.Schema == super::Manifest::Schema
				&& Manifest.Tree == Entry.Name
				&& Manifest.Cache_Key == Entry.Source
				&& Entry.Producer == super::Cache::Producer(&Manifest.Schema)
		});

		if Known && Decoded.is_some() {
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
			Removed.Pruned_Manifests += 1;

			if !Removed.Pruned_Trees.contains(&Entry.Name) {
				Removed.Pruned_Trees.push(Entry.Name.clone());
			}

			let Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Output_Changed,
			)
			.With_Changed(true)
			.With_Success(true);

			let _ = ::Generator::Stage::Record(
				"Maintain.Documentation.Publish.Gc.Pruned",
				"Element/Maintain/Configuration/Source/Documentation/Publish/Gc.rs",
				Hosted::Stage::Measured::default(),
				Detail,
			);
		}
	}

	let _ = Hosted::Stage::Cache::Collect(&Manager, None);

	Removed.Pruned_Trees.sort();

	Removed
}

use std::path::Path;
