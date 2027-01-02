//! # ToolsCore::PruneIncremental::Print_Report: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Print_Report` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Print the human report. The display list is capped; the summary counts and
/// the deletion set are not.
pub(super) fn Fn(Report: &Report, Options: &Options) {
	if Report.Refused || (Report.ExitCode != 0 && Report.Sections.is_empty()) {
		eprintln!("{}", Report.Message);

		for Error in &Report.Errors {
			eprintln!("  {Error}");
		}

		return;
	}

	let Mode = match Options.Apply {
		true => "PRUNE",

		false => "DRY-RUN",
	};

	for Section in &Report.Sections {
		match Section.Kind.as_str() {
			"incremental" => {
				println!(
					"\n[{Mode}] {}/incremental: {} stale session(s), {:.1} MiB reclaimable (keep newest {} per crate)",
					Section.Profile.clone().unwrap_or_default(),
					Section.CandidateCount,
					MiB(Section.CandidateBytes),
					Report.Keep
				);
			},

			"temp" => {
				println!(
					"\n[{Mode}] tmp: {} stale entry(ies), {:.1} MiB reclaimable",
					Section.CandidateCount,
					MiB(Section.CandidateBytes)
				);
			},

			"cache" => {
				println!(
					"\n[{Mode}] build-reactor: {} stale entry(ies), {:.1} MiB reclaimable",
					Section.CandidateCount,
					MiB(Section.CandidateBytes)
				);
			},

			Other => {
				println!(
					"\n[{Mode}] {Other}: {} stale entry(ies), {:.1} MiB reclaimable",
					Section.CandidateCount,
					MiB(Section.CandidateBytes)
				);
			},
		}

		let Shown = Section.Candidates.len().min(Display_Limit);

		for Item in Section.Candidates.iter().take(Display_Limit) {
			let Suffix = if Item.Selected {
				String::new()
			} else {
				"  [kept: budget]".to_string()
			};

			match Section.Kind.as_str() {
				"incremental" => {
					println!(
						"  {:>8} MiB  {}  {}  ({}){Suffix}",
						format!("{:.1}", MiB(Item.Bytes)),
						Item.Crate.clone().unwrap_or_default(),
						Item.Name,
						Item.Mode.clone().unwrap_or_default()
					);
				},

				_ => {
					println!(
						"  {:>8} MiB  {}{Suffix}",
						format!("{:.1}", MiB(Item.Bytes)),
						Item.Name
					);
				},
			}
		}

		if Section.Candidates.len() > Shown {
			println!(
				"  ... and {} more (use --JSON for the full list)",
				Section.Candidates.len() - Shown
			);
		}
	}

	if !Report.Message.is_empty() {
		println!("\n{}", Report.Message);
	}

	for Error in &Report.Errors {
		eprintln!("  {Error}");
	}
}


use super::MiB::Fn as MiB;
use super::Display_Limit::Const as Display_Limit;
use super::Options::Struct as Options;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
