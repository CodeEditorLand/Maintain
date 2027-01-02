//! # ToolsCore::PruneIncremental::Scan_Incremental: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Scan_Incremental` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Scan `<TargetDir>/<profile>/incremental` and return one section per profile
/// with candidates beyond the newest `Keep` sessions per crate.
pub(super) fn Fn(
	TargetDir: &Path,

	Profile: Option<&str>,

	Keep: usize,

	Pattern: &regex::Regex,
) -> Vec<SectionReport> {
	let mut Profiles: Vec<String> = Vec::new();

	match Profile {
		Some(Name) => {
			let ProfileDir = TargetDir.join(Name);

			if Is_Real_Dir(&ProfileDir)
				&& Is_Real_Dir(&ProfileDir.join("incremental"))
			{
				Profiles.push(Name.to_string());
			}
		},

		None => {
			if let Ok(Entries) = std::fs::read_dir(TargetDir) {
				for Entry in Entries.filter_map(Result::ok) {
					let Ok(FileType) = Entry.file_type() else {
						continue;
					};

					if FileType.is_symlink() || !FileType.is_dir() {
						continue;
					}

					let Name = Entry.file_name().to_string_lossy().to_string();

					if Name == Trash_Directory {
						continue;
					}

					if Is_Real_Dir(&Entry.path().join("incremental")) {
						Profiles.push(Name);
					}
				}
			}
		},
	}

	Profiles.sort();

	let mut Sections: Vec<SectionReport> = Vec::new();

	for ProfileName in Profiles {
		let Incremental = TargetDir.join(&ProfileName).join("incremental");

		let Ok(Entries) = std::fs::read_dir(&Incremental) else {
			continue;
		};

		let mut Groups: BBTreeMap<String, Vec<Session>> = BBTreeMap::new();

		for Entry in Entries.filter_map(Result::ok) {
			let Ok(FileType) = Entry.file_type() else {
				continue;
			};

			if FileType.is_symlink() || !FileType.is_dir() {
				continue;
			}

			let Full = Entry.path();

			let Name = Entry.file_name().to_string_lossy().to_string();

			let (Crate, ModeName) = match Pattern.captures(&Name) {
				Some(Capture) => {
					(Capture[1].to_string(), Capture[3].to_string())
				},

				None => (Name.clone(), "?".to_string()),
			};

			let Mtime = Mtime_Ms(&Full);

			Groups.entry(Crate).or_default().push(Session {
				Full,

				Name,

				Mtime,

				ModeName,
			});
		}

		let mut Stale: Vec<(String, Session)> = Vec::new();

		for (Crate, mut Sessions) in Groups {
			// Newest first; name ascending breaks equal-mtime ties
			// deterministically (matching the PowerShell fallback).
			Sessions.sort_by(|Left, Right| {
				Right
					.Mtime
					.cmp(&Left.Mtime)
					.then_with(|| Left.Name.cmp(&Right.Name))
			});

			for Session in Sessions.into_iter().skip(Keep) {
				Stale.push((Crate.clone(), Session));
			}
		}

		// Size every stale session on the shared bounded worker pool: the
		// directory walks are independent and I/O-latency bound, and the
		// ordered map returns one size per session in the order the sequential
		// loop used, so candidate bytes and the sorted report are identical.
		let Sizes = Hosted::Execution::Parallel::Parallel_Map(
			&Stale,
			Hosted::Execution::Worker::Derivation_Workers(),
			|_Index, (_Crate, Session)| DirBytes(&Session.Full),
		);

		let mut Candidates: Vec<Candidate> = Vec::new();

		for ((Crate, Session), Bytes) in Stale.into_iter().zip(Sizes) {
			Candidates.push(Candidate {
				Kind: "incremental".to_string(),

				Profile: Some(ProfileName.clone()),

				Crate: Some(Crate),

				Mode: Some(Session.ModeName),

				Name: Session.Name.clone(),

				Bytes,

				MtimeMs: Session.Mtime,

				Path: Session.Full.to_string_lossy().to_string(),

				Selected: false,

				Removed: false,

				Parent: Incremental.clone(),

				Full: Session.Full,

				IsDirectory: true,
			});
		}

		if Candidates.is_empty() {
			continue;
		}

		Candidates.sort_by(|Left, Right| {
			Right
				.Bytes
				.cmp(&Left.Bytes)
				.then_with(|| Left.Name.cmp(&Right.Name))
		});

		Sections.push(SectionReport {
			Kind: "incremental".to_string(),

			Profile: Some(ProfileName.clone()),

			Path: Incremental.to_string_lossy().to_string(),

			Candidates,

			..Default::default()
		});
	}

	Sections
}


use super::Is_Real_Dir::Fn as Is_Real_Dir;
use super::Mtime_Ms::Fn as Mtime_Ms;
use super::DirBytes::Fn as DirBytes;
use super::Trash_Directory::Const as Trash_Directory;
use super::Candidate::Struct as Candidate;
use super::SectionReport::Struct as SectionReport;
use super::Session::Struct as Session;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
