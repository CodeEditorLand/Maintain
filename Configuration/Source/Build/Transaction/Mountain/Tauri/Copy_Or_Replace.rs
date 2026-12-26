//! # Build::Transaction::Mountain::Tauri::Copy_Or_Replace: Copies `Source` to `Dest` as real files; never creates a symlink.

/// Copies `Source` to `Dest` as real files; never creates a symlink.
///
/// A symlink into another Element's `Target` is not a bundle: it dangles as
/// soon as that tree is cleaned, and a `.app` that leaves the repo cannot
/// resolve it. The copy is incremental - a file whose destination already has
/// the same size and mtime is left alone - so a rebuild does not rewrite an
/// unchanged tree.
pub(crate) fn Fn(
	Source:&std::path::Path,

	Dest:&std::path::Path,
) -> std::io::Result<()> {

	let Metadata = std::fs::symlink_metadata(Source)?;

	// A stale symlink at the destination is removed first: `create_dir_all`
	// and `copy` would otherwise follow it and write through to its target.
	if let Ok(Existing) = std::fs::symlink_metadata(Dest) {
		if Existing.file_type().is_symlink() {
			std::fs::remove_file(Dest)?;
		}
	}

	if Metadata.is_dir() {
		std::fs::create_dir_all(Dest)?;

		for Entry in std::fs::read_dir(Source)? {
			let Entry = Entry?;

			Copy_Or_Replace(&Entry.path(), &Dest.join(Entry.file_name()))?;
		}

		return Ok(());
	}

	// A destination that exists as a directory (a stale layout) is replaced,
	// not merged into.
	if let Ok(Existing) = std::fs::symlink_metadata(Dest) {
		if Existing.is_dir() && !Existing.file_type().is_symlink() {
			std::fs::remove_dir_all(Dest)?;
		}
	}

	if let (Ok(Src), Ok(Dst)) =
		(std::fs::metadata(Source), std::fs::metadata(Dest))

	{
		if Src.len() == Dst.len() && Src.modified().ok() == Dst.modified().ok()

		{
			return Ok(());
		}
	}

	std::fs::copy(Source, Dest).map(|_| ())
}

use std::{
	fs::read_to_string,
	path::{Path, PathBuf},
};

use serde::Serialize;

use serde_json::Value;

use Compositional::Build::Build::Struct as Build;

use self::Fn as Copy_Or_Replace;

use crate::Build::Transaction::Mountain::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
		Materialize_Static_Application_At::Fn as Materialize_Static_Application_At,
		Prepare_Frontend::Fn as Prepare_Frontend,
	},
};
