//! # ToolsCore::PruneIncremental::Remove_Candidate: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Remove_Candidate` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Re-validate one candidate and remove it through the trash directory:
/// atomic rename first, recursive removal second.
pub(super) fn Fn(
	TargetDir: &Path,

	Candidate: &Candidate,

	RunDir: &Path,

	Seq: u64,
) -> Result<(), String> {
	if Candidate.Name.is_empty()
		|| Candidate.Name == "."
		|| Candidate.Name == ".."
		|| Candidate.Name.contains('/')
		|| Candidate.Name.contains('\\')
		|| Candidate.Name.contains(':')
	{
		return Err(format!(
			"refusing unsafe candidate name: {:?}",
			Candidate.Name
		));
	}

	if Candidate.Full.parent() != Some(Candidate.Parent.as_path())
		|| Candidate.Full.file_name().and_then(|Each| Each.to_str())
			!= Some(Candidate.Name.as_str())
	{
		return Err(format!(
			"refusing candidate outside its expected parent: {}",
			Candidate.Full.display()
		));
	}

	if !Candidate.Full.starts_with(TargetDir) {
		return Err(format!(
			"refusing candidate outside target directory: {}",
			Candidate.Full.display()
		));
	}

	match Candidate.Kind.as_str() {
		"incremental" => {
			if Candidate.Parent.file_name().and_then(|Each| Each.to_str())
				!= Some("incremental")
			{
				return Err(format!(
					"refusing incremental candidate with unexpected parent: {}",
					Candidate.Full.display()
				));
			}
		},

		"temp" => {
			if Candidate.Parent != TargetDir.join("tmp") {
				return Err(format!(
					"refusing temp candidate with unexpected parent: {}",
					Candidate.Full.display()
				));
			}
		},

		"cache" => {
			if Candidate.Parent != TargetDir
				|| Candidate.Name != "build-reactor"
			{
				return Err(format!(
					"refusing cache candidate outside build-reactor: {}",
					Candidate.Full.display()
				));
			}
		},

		Other => {
			return Err(format!("refusing unknown candidate kind: {Other}"));
		},
	}

	let Metadata = match std::fs::symlink_metadata(&Candidate.Full) {
		Ok(Metadata) => Metadata,

		Err(Cause) => {
			return Err(format!(
				"cannot inspect {}: {Cause}",
				Candidate.Full.display()
			));
		},
	};

	if Metadata.file_type().is_symlink() {
		return Err(format!(
			"refusing to remove symlink or reparse point: {}",
			Candidate.Full.display()
		));
	}

	if Metadata.file_type().is_dir() != Candidate.IsDirectory {
		return Err(format!(
			"refusing to remove {}: entry type changed since scan",
			Candidate.Full.display()
		));
	}

	let Tombstone = RunDir.join(format!("{Seq:06}-{}", Candidate.Name));

	if Tombstone.exists() {
		return Err(format!(
			"trash entry already exists: {}",
			Tombstone.display()
		));
	}

	std::fs::rename(&Candidate.Full, &Tombstone).map_err(|Cause| {
		format!(
			"failed to stage {} for removal: {Cause}",
			Candidate.Full.display()
		)
	})?;

	Remove_Path(&Tombstone).map_err(|Cause| {
		format!(
			"staged {} at {}, but cleanup failed: {Cause}",
			Candidate.Full.display(),
			Tombstone.display()
		)
	})
}


use super::Remove_Path::Fn as Remove_Path;
use super::Candidate::Struct as Candidate;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
