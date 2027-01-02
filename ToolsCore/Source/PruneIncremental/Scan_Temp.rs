//! # ToolsCore::PruneIncremental::Scan_Temp: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Scan_Temp` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Scan `<TargetDir>/tmp`; every direct entry is a candidate (the directory
/// itself is kept).
pub(super) fn Fn(TargetDir: &Path) -> Option<SectionReport> {
	let Temp = TargetDir.join("tmp");

	if !Is_Real_Dir(&Temp) {
		return None;
	}

	let Ok(Entries) = std::fs::read_dir(&Temp) else {
		return None;
	};

	let mut Discovered: Vec<(String, PathBuf, bool, u64)> = Vec::new();

	for Entry in Entries.filter_map(Result::ok) {
		let Ok(FileType) = Entry.file_type() else {
			continue;
		};

		if FileType.is_symlink() {
			continue;
		}

		let Full = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Name.is_empty()
			|| Name == "."
			|| Name == ".."
			|| Name.contains('/')
			|| Name.contains('\\')
		{
			continue;
		}

		let IsDirectory = FileType.is_dir();

		let Mtime = Mtime_Ms(&Full);

		Discovered.push((Name, Full, IsDirectory, Mtime));
	}

	let Sizes = Hosted::Execution::Parallel::Parallel_Map(
		&Discovered,
		Hosted::Execution::Worker::Derivation_Workers(),
		|_Index, (_Name, Full, IsDirectory, _Mtime)| {
			if *IsDirectory {
				DirBytes(Full)
			} else {
				std::fs::symlink_metadata(Full)
					.map(|Each| Each.len())
					.unwrap_or(0)
			}
		},
	);

	let mut Candidates: Vec<Candidate> = Vec::new();

	for ((Name, Full, IsDirectory, Mtime), Bytes) in
		Discovered.into_iter().zip(Sizes)
	{
		Candidates.push(Candidate {
			Kind: "temp".to_string(),

			Profile: None,

			Crate: None,

			Mode: None,

			Name,

			Bytes,

			MtimeMs: Mtime,

			Path: Full.to_string_lossy().to_string(),

			Selected: false,

			Removed: false,

			Parent: Temp.clone(),

			Full,

			IsDirectory,
		});
	}

	if Candidates.is_empty() {
		return None;
	}

	Candidates.sort_by(|Left, Right| {
		Right.Bytes.cmp(&Left.Bytes).then_with(|| Left.Name.cmp(&Right.Name))
	});

	Some(SectionReport {
		Kind: "temp".to_string(),

		Profile: None,

		Path: Temp.to_string_lossy().to_string(),

		Candidates,

		..Default::default()
	})
}


use super::Is_Real_Dir::Fn as Is_Real_Dir;
use super::Mtime_Ms::Fn as Mtime_Ms;
use super::DirBytes::Fn as DirBytes;
use super::Candidate::Struct as Candidate;
use super::SectionReport::Struct as SectionReport;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
