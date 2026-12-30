//! # Documentation::Publish::Cache: recorded publish manifest metadata in the shared cache
//!
//! ## Contract
//!
//! - `Record(LandRoot, Manifest) -> bool`: stores the typed manifest under
//!   `Hosted::Cache::Manager` namespace `maintain-documentation-publish`, slot
//!   `<Tree>`, producer digest of the schema and source digest `Cache_Key`,
//!   then evicts older recorded manifests for the same tree.
//! - `Current(LandRoot, Manifest) -> bool`: true when the recorded entry matches
//!   the manifest's full key identity.
//! - `Expected(LandRoot, Tree) -> Option<Manifest>`: the newest valid recorded
//!   manifest for `Tree`, even when its `Cache_Key` is stale, so verification
//!   can prove the tree matches its recorded publish metadata.
//!
//! ## Limits
//!
//! - Best-effort advisory metadata; no second cache, JSON file or store kind.

/// Cache namespace for publish manifests.
pub const Namespace:&str = "maintain-documentation-publish";

fn Key(Manifest:&Manifest::Struct) -> Result<Hosted::Cache::Key::Key, String> {
	let Producer = Hosted::Stage::Digest_Parts(&[
		"documentation-publish-producer/1",
		Manifest.Schema.as_str(),
	]);

	Hosted::Cache::Key::Key::Of(
		Namespace,
		&Manifest.Tree,
		&Producer,
		&Manifest.Cache_Key,
	)
}

/// Record one manifest in the shared cache.
pub fn Record(LandRoot:&Path, Manifest:&Manifest::Struct) -> bool {
	let Ok(Key) = Key(Manifest) else {
		return false;
	};

 	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

 	if Manager.Write(&Key, Manifest).is_err() {
 		return false;
 	}

 	let New_Updated = match Manager.Read_Entry(&Key) {
 		Hosted::Cache::Manager::Read::Hit(Entry) => Entry.Updated,

 		_ => 0,
 	};

 	for Entry in Manager.Entries() {
 		if Entry.Namespace != Namespace
 			|| Entry.Name != Manifest.Tree
 			|| Entry.Source == Manifest.Cache_Key
 			|| Entry.Updated > New_Updated
 		{
 			continue;
 		}

 		let Ok(Older) = Hosted::Cache::Key::Key::Of(
 			&Entry.Namespace,
 			&Entry.Name,
 			&Entry.Producer,
 			&Entry.Source,
 		) else {
 			continue;
 		};

 		let _ = Manager.Evict(&Older);
 	}

 	true
}

/// Whether the recorded manifest matches this manifest's full key identity.
pub fn Current(LandRoot:&Path, Manifest:&Manifest::Struct) -> bool {
	let Ok(Key) = Key(Manifest) else {
		return false;
	};

	match Hosted::Stage::Cache::Manager_Of(LandRoot).Read::<Manifest::Struct>(&Key) {
		Hosted::Cache::Manager::Read::Hit(_) => true,

		_ => false,
	}
}

/// The previously recorded manifest for one tree, if decodable.
pub fn Expected(LandRoot:&Path, Tree:&str) -> Option<Manifest::Struct> {
	Hosted::Stage::Cache::Manager_Of(LandRoot)
		.Entries()
		.into_iter()
 		.filter(|Entry| Entry.Namespace == Namespace && Entry.Name == Tree)
 		.filter_map(|Entry| {
 			let Manifest =
 				serde_json::from_value::<Manifest::Struct>(Entry.Payload).ok()?;

 			match Manifest.Schema == Manifest::Schema
 				&& Manifest.Tree == Tree
 				&& Manifest.Cache_Key == Entry.Source
 			{
 				true => Some((Entry.Updated, Entry.Source, Manifest)),

 				false => None,
 			}
 		})
 		.max_by_key(|(Updated, Source, _)| (*Updated, Source.clone()))
 		.map(|(_, _, Manifest)| Manifest)
}

use std::path::Path;

use crate::Documentation::Publish::Manifest;
