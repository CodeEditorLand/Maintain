//! # ToolsCore::PruneIncremental::Select_Candidates: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Select_Candidates` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Select candidates under `--Keep`/budget rules and fill section counts.
/// Returns `Some((projected_bytes, budget_met))` when a budget is set.
pub(super) fn Fn(
	Sections: &mut [SectionReport],

	Budget: Option<u64>,

	TotalBytes: Option<u64>,
) -> Option<(u64, bool)> {
	let mut All: Vec<(usize, usize, u64)> = Vec::new();

	for (SIndex, Section) in Sections.iter().enumerate() {
		for (CIndex, Item) in Section.Candidates.iter().enumerate() {
			All.push((SIndex, CIndex, Item.Bytes));
		}
	}

	let mut Chosen = vec![false; All.len()];

	let Budget_Outcome = match Budget {
		None => {
			for Flag in Chosen.iter_mut() {
				*Flag = true;
			}

			None
		},

		Some(Budget) => {
			let mut Remaining = TotalBytes.unwrap_or(0);

			let mut Order: Vec<usize> = (0..All.len()).collect();

			Order.sort_by(|&Left, &Right| {
				let LeftBytes = All[Left].2;

				let RightBytes = All[Right].2;

				RightBytes
					.cmp(&LeftBytes)
					.then_with(|| All[Left].0.cmp(&All[Right].0))
					.then_with(|| {
						Sections[All[Left].0].Candidates[All[Left].1].Name.cmp(
							&Sections[All[Right].0].Candidates[All[Right].1]
								.Name,
						)
					})
			});

			for Index in Order {
				if Remaining <= Budget {
					break;
				}

				Chosen[Index] = true;

				Remaining = Remaining.saturating_sub(All[Index].2);
			}

			Some((Remaining, Remaining <= Budget))
		},
	};

	for (Index, (SIndex, CIndex, _)) in All.iter().enumerate() {
		Sections[*SIndex].Candidates[*CIndex].Selected = Chosen[Index];
	}

	for Section in Sections.iter_mut() {
		Section.CandidateCount = Section.Candidates.len();

		Section.CandidateBytes =
			Section.Candidates.iter().map(|Each| Each.Bytes).sum();

		Section.SelectedCount =
			Section.Candidates.iter().filter(|Each| Each.Selected).count();

		Section.SelectedBytes = Section
			.Candidates
			.iter()
			.filter(|Each| Each.Selected)
			.map(|Each| Each.Bytes)
			.sum();
	}

	Budget_Outcome
}


use super::SectionReport::Struct as SectionReport;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
