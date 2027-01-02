//! # ToolsCore::PruneIncremental::Run_With_Probe: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Run_With_Probe` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Run `Maintain Clean` with an injected active-process probe (used by tests to
/// pin the guard and the pre-delete re-check deterministically).
pub(crate) fn Fn(
	Root: &Path,

	Options: &Options,

	Probe: &dyn Fn() -> Vec<String>,
) -> Report {
	let Keep = Options.Keep.max(1);

	let TargetDir = Resolve_Target(Root, &Options.TargetDir);

	let mut Out = Base_Report(Options, &TargetDir, Keep);

	if Options.Profile.is_some() && Options.Scope != Scope::Incremental {
		Out.ExitCode = 1;

		Out.Message = format!(
			"--Profile applies only to Incremental cleanup; scope {} does not accept it",
			Options.Scope.Label()
		);

		return Out;
	}

	if let Some(Profile) = &Options.Profile {
		if let Err(Cause) = Validate_Profile(Profile) {
			Out.ExitCode = 1;

			Out.Message = Cause;

			return Out;
		}
	}

	if !TargetDir.is_dir() {
		Out.ExitCode = 1;

		Out.Message =
			format!("Target directory not found: {}", TargetDir.display());

		return Out;
	}

	let Active = Probe();

	if !Active.is_empty() && !Options.Force {
		Out.Refused = true;

		Out.ExitCode = 2;

		Out.ActiveProcesses = Sorted_Unique(&Active);

		Out.Message = Refusal_Message(&Out.ActiveProcesses);

		return Out;
	}

	if Options.Budget.is_some() {
		let Total = DirBytes(&TargetDir);

		Out.TotalBytes = Some(Total);

		Out.BudgetBytes = Options.Budget;

		Out.ProjectedBytes = Some(Total);

		Out.BudgetMet = Options.Budget.map(|Budget| Total <= Budget);
	}

	let Pattern = Hosted::Regex::Compile::Fn(Session_Pattern)
		.expect("session pattern regex is valid");

	let mut Sections: Vec<SectionReport> = Vec::new();

	if Options.Scope.Includes_Incremental() {
		Sections.extend(Scan_Incremental(
			&TargetDir,
			Options.Profile.as_deref(),
			Keep,
			&Pattern,
		));
	}

	if Options.Scope.Includes_Temp() {
		if let Some(Section) = Scan_Temp(&TargetDir) {
			Sections.push(Section);
		}
	}

	if Options.Scope.Includes_Cache() {
		if let Some(Section) = Scan_Cache(&TargetDir) {
			Sections.push(Section);
		}
	}

	if let Some((Projected, Met)) =
		Select_Candidates(&mut Sections, Options.Budget, Out.TotalBytes)
	{
		Out.ProjectedBytes = Some(Projected);

		Out.BudgetMet = Some(Met);
	}

	Out.CandidateCount = Sections.iter().map(|Each| Each.CandidateCount).sum();

	Out.CandidateBytes = Sections.iter().map(|Each| Each.CandidateBytes).sum();

	Out.SelectedCount = Sections.iter().map(|Each| Each.SelectedCount).sum();

	Out.SelectedBytes = Sections.iter().map(|Each| Each.SelectedBytes).sum();

	if Out.CandidateCount == 0 {
		Out.Sections = Sections;

		Out.Message = Empty_Message(Options, &TargetDir, Keep, Out.BudgetMet);

		return Out;
	}

	if Options.Apply && Out.SelectedCount > 0 {
		if !Options.Force {
			let ActiveNow = Probe();

			if !ActiveNow.is_empty() {
				Out.Refused = true;

				Out.ExitCode = 2;

				Out.ActiveProcesses = Sorted_Unique(&ActiveNow);

				Out.Message = Refusal_Message(&Out.ActiveProcesses);

				Out.Sections = Sections;

				return Out;
			}
		}

		let TrashRoot = TargetDir.join(Trash_Directory);

		// Retry cleanup of any tombstone a previous --Apply could not finish.
		if TrashRoot.exists() {
			let _ = Remove_Path(&TrashRoot);
		}

		let RunDir = TrashRoot.join(format!(
			"run-{}-{}",
			std::process::id(),
			Hosted::Time::Now_Nanos::Fn()
		));

		if let Err(Cause) = std::fs::create_dir_all(&RunDir) {
			Out.Failed = Out.SelectedCount;

			Out.Errors.push(format!(
				"cannot create trash directory {}: {Cause}",
				RunDir.display()
			));

			Out.ExitCode = 1;

			Out.Message = format!("failed to prepare safe deletion: {Cause}");

			Out.Sections = Sections;

			return Out;
		}

		let mut Order: Vec<(usize, usize)> = Vec::new();

		for (SIndex, Section) in Sections.iter().enumerate() {
			for (CIndex, Item) in Section.Candidates.iter().enumerate() {
				if Item.Selected {
					Order.push((SIndex, CIndex));
				}
			}
		}

		Order.sort_by(|&(LeftS, LeftC), &(RightS, RightC)| {
			let Left = &Sections[LeftS].Candidates[LeftC];

			let Right = &Sections[RightS].Candidates[RightC];

			Right
				.Bytes
				.cmp(&Left.Bytes)
				.then_with(|| LeftS.cmp(&RightS))
				.then_with(|| Left.Name.cmp(&Right.Name))
		});

		let mut Seq: u64 = 0;

		for (SIndex, CIndex) in Order {
			Seq += 1;

			let Outcome = {
				Remove_Candidate(
					&TargetDir,
					&Sections[SIndex].Candidates[CIndex],
					&RunDir,
					Seq,
				)
			};

			match Outcome {
				Ok(()) => {
					let Bytes = Sections[SIndex].Candidates[CIndex].Bytes;

					Sections[SIndex].Candidates[CIndex].Removed = true;

					Sections[SIndex].Removed += 1;

					Sections[SIndex].RemovedBytes += Bytes;

					Out.Removed += 1;

					Out.RemovedBytes += Bytes;
				},

				Err(Cause) => {
					Out.Failed += 1;

					Out.Errors.push(Cause);
				},
			}
		}

		// Best-effort cleanup: non-empty trash (locked leftovers) stays for the
		// next --Apply to retry.
		let _ = std::fs::remove_dir(&RunDir);

		let _ = std::fs::remove_dir(&TrashRoot);

		if Out.Failed > 0 {
			Out.ExitCode = 1;
		}
	}

	Out.Sections = Sections;

	Out.Message = Summarize(&Out, Options);

	Out
}


use super::Base_Report::Fn as Base_Report;
use super::Resolve_Target::Fn as Resolve_Target;
use super::Validate_Profile::Fn as Validate_Profile;
use super::Refusal_Message::Fn as Refusal_Message;
use super::Sorted_Unique::Fn as Sorted_Unique;
use super::Empty_Message::Fn as Empty_Message;
use super::Select_Candidates::Fn as Select_Candidates;
use super::Scan_Incremental::Fn as Scan_Incremental;
use super::Scan_Temp::Fn as Scan_Temp;
use super::Scan_Cache::Fn as Scan_Cache;
use super::Remove_Candidate::Fn as Remove_Candidate;
use super::Remove_Path::Fn as Remove_Path;
use super::DirBytes::Fn as DirBytes;
use super::Summarize::Fn as Summarize;
use super::Session_Pattern::Const as Session_Pattern;
use super::Trash_Directory::Const as Trash_Directory;
use super::Options::Struct as Options;
use super::SectionReport::Struct as SectionReport;
use super::Report::Struct as Report;
use super::Scope::Enum as Scope;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
