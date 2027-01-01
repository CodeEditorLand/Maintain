//! # Documentation::Publish::Cache: recorded publish manifest metadata in the shared cache
//!
//! ## Contract
//!
//! - `Record(LandRoot, Manifest) -> bool`: stores the typed manifest under
//!   `Hosted::Cache::Manager` namespace `maintain-documentation-publish`, slot
//!   `<Tree>`, producer digest of the schema and source digest `Cache_Key` (the
//!   one slot per tree replaces any previous recorded manifest).
//! - `Current(LandRoot, Manifest) -> bool`: true when the recorded entry
//!   matches the manifest's full key identity.
//! - `Expected(LandRoot, Tree) -> Option<Manifest>`: the valid recorded
//!   manifest for `Tree` (schema/tree/producer/source identity match), even
//!   when its `Cache_Key` is stale, so verification can prove the tree matches
//!   its recorded publish metadata.
//!
//! ## Limits
//!
//! - Best-effort advisory metadata; no second cache, JSON file or store kind.

/// Cache namespace for publish manifests.
pub const Namespace: &str = "maintain-documentation-publish";

/// Producer digest for one publish manifest schema.
pub fn Producer(Schema: &str) -> String {
	Hosted::Stage::Digest_Parts(&["documentation-publish-producer/1", Schema])
}

fn Key(Manifest: &Manifest::Struct) -> Result<Hosted::Cache::Key::Key, String> {
	let Producer = Producer(&Manifest.Schema);

	Hosted::Cache::Key::Key::Of(
		Namespace,
		&Manifest.Tree,
		&Producer,
		&Manifest.Cache_Key,
	)
}

/// Record one manifest in the shared cache.
pub fn Record(LandRoot: &Path, Manifest: &Manifest::Struct) -> bool {
	let Ok(Key) = Key(Manifest) else {
		return false;
	};

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	Manager.Write(&Key, Manifest).is_ok()
}

/// Whether the recorded manifest matches this manifest's full key identity.
pub fn Current(LandRoot: &Path, Manifest: &Manifest::Struct) -> bool {
	let Ok(Key) = Key(Manifest) else {
		return false;
	};

	match Hosted::Stage::Cache::Manager_Of(LandRoot)
		.Read::<Manifest::Struct>(&Key)
	{
		Hosted::Cache::Manager::Read::Hit(_) => true,

		_ => false,
	}
}

/// The valid recorded manifest for one tree, if decodable.
pub fn Expected(LandRoot: &Path, Tree: &str) -> Option<Manifest::Struct> {
	Hosted::Stage::Cache::Manager_Of(LandRoot)
		.Entries()
		.into_iter()
		.filter(|Entry| Entry.Namespace == Namespace && Entry.Name == Tree)
		.find_map(|Entry| {
			let Manifest =
				serde_json::from_value::<Manifest::Struct>(Entry.Payload)
					.ok()?;

			let Expected_Producer = Producer(&Manifest.Schema);

			match Manifest.Schema == Manifest::Schema
				&& Manifest.Tree.as_str() == Tree
				&& Manifest.Cache_Key == Entry.Source
				&& Entry.Producer == Expected_Producer
			{
				true => Some(Manifest),

				false => None,
			}
		})
}

use std::path::Path;

use crate::Documentation::Publish::Manifest;
