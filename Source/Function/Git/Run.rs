//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Run.rs
//=============================================================================//
// Module: Run
//
// Brief Description: The `repository` verb: one operation over the tree.
//
// WHY THIS EXISTS:
// ================
//
// Every operation below has the same shape: resolve the tree, then do one
// thing to each repository and print what happened. Putting that shape in
// one place means a new operation is a match arm rather than a second
// traversal, and it means `--dry-run` is honoured once for every operation
// instead of being re-implemented in each verb.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so this verb reads the same root
//   as every other verb in the binary.
// - A private walk: the repositories come from `Tree`, never from a second
//   enumeration here.
// - Output without an address: every line names the repository it is about,
//   because one run covers many.
//=============================================================================//

use std::path::Path;

use crate::Interface::{
	Error::Result,
	Git::{
		Change::Kind::Kind,
		Report::Report,
		Repository::Repository,
		Verb::Verb,
	},
};

/// Run one repository operation over every repository of the tree.
pub fn Fn(Root:&Path, Operation:Verb, DryRun:bool) -> Result<()> {
	let Tree = crate::Function::Git::Tree::Fn(Root)?;

	if DryRun {
		println!("[dry-run] {} repositories", Tree.len());
	}

	for Target in &Tree {
		match Operation {
			Verb::Status => Show(Target)?,

			Verb::Hooks => Line(
				Target,
				&crate::Function::Git::Hooks::Apply(Target, DryRun)?,
			),

			Verb::Sync => Line(
				Target,
				&crate::Function::Git::Sync::Apply(Target, DryRun)?,
			),

			Verb::Absorb => Line(
				Target,
				&crate::Function::Git::Absorb::Apply(Target, DryRun)?,
			),

			Verb::Garbage => Line(
				Target,
				&crate::Function::Git::Garbage::Apply(Target, DryRun)?,
			),

			Verb::CommitGraph => Line(
				Target,
				&crate::Function::Git::CommitGraph::Apply(Target, DryRun)?,
			),

			Verb::PruneRemote => Line(
				Target,
				&crate::Function::Git::PruneRemote::Apply(Target, DryRun)?,
			),
		}
	}

	Ok(())
}

/// Print one repository's report: a summary, its changes, its submodules.
fn Show(Target:&Repository) -> Result<()> {
	let Summary = Report {
		Repository: Target.clone(),
		Changes: crate::Function::Git::Status::Fn(Target)?,
		Submodules: crate::Function::Git::Submodules::Fn(Target)?,
	};

	println!(
		"{}\t{} changes\t{} submodules",
		Summary.Repository.Path.display(),
		Summary.Changes.len(),
		Summary.Submodules.len()
	);

	for Each in &Summary.Changes {
		println!("\t{}\t{}", Label(&Each.Kind), Each.Path.display());
	}

	for Each in &Summary.Submodules {
		println!(
			"\tsubmodule\t{}\t{}\t{}",
			Each.Name,
			Each.Path.display(),
			State(Each.Initialised)
		);
	}

	Ok(())
}

/// Print one line for one repository and the message its verb returned.
fn Line(Target:&Repository, Message:&str) {
	println!("{}\t{}", Target.Path.display(), Message);
}

/// The word a report uses for a change.
fn Label(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Added => "added",
		Kind::Modified => "modified",
		Kind::Deleted => "deleted",
		Kind::Renamed => "renamed",
		Kind::Untracked => "untracked",
		Kind::Conflicted => "conflicted",
	}
}

/// The word a report uses for a submodule's presence on disk.
fn State(Initialised:bool) -> &'static str {
	if Initialised { "initialised" } else { "declared" }
}
