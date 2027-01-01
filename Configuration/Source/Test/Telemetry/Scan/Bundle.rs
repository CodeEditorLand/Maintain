//! # Test::Telemetry::Scan::Bundle: Scan every JavaScript file of one bundle, and report one result.

/// Scan every JavaScript file of one bundle, and report one result.
pub(crate) fn Fn(
	Name: &str,

	Directory: &Path,

	DryRun: bool,
) -> ErrorResultType<(
	Common::Notice::ContainerCount,
	Common::Notice::ContainerCount,
)> {
	if !Directory.is_dir() {
		println!("  skip\t{}\tnot built\t{}", Name, Directory.display());

		return Ok((
			Common::Notice::ContainerCount::Zero(),
			Common::Notice::ContainerCount::Zero(),
		));
	}

	if DryRun {
		println!("  plan\tinspect\t{}", Directory.display());

		return Ok((
			Common::Notice::ContainerCount::Zero(),
			Common::Notice::ContainerCount::Zero(),
		));
	}

	let Found = ::Runtime::Walk::Fn::Fn(
		Directory,
		// The two trees are pruned at the directory rather than filtered by
		// path after every entry has already been paid for.
		|Entry: &Entry| {
			Entry.Name != "node_modules" && Entry.Name != "Documentation"
		},
		|Entry: &Entry| {
			Entry.File
				&& (Entry.Path).extension().and_then(|Each| Each.to_str())
					== Some("js")
		},
	);

	// Every bundle file is one read and one pattern scan, so the checks run
	// on the pool and the offenders are collected in walk order.
	let Clean = ::Runtime::Pool::Ordered::Fn::Fn(
		&Found.Paths,
		|At: &PathBuf| -> ErrorResultType<bool> {
			let Bytes = fs::read(At).map_err(RuntimeErrorEnum::IO)?;

			Ok(crate::Test::Telemetry::Match::Hits::Fn(&Bytes).is_empty())
		},
	)?;

	let Files = Common::Notice::ContainerCount::New(Found.Paths.len() as u64);

	let Offenders: Vec<PathBuf> = Found
		.Paths
		.iter()
		.zip(Clean)
		.filter_map(|(At, Clean)| {
			match Clean {
				true => None,

				false => Some(At.clone()),
			}
		})
		.collect();

	match Offenders.is_empty() {
		true => {
			println!("  pass\t{}\t{}\tfiles", Name, Files.Value());

			Ok((
				Common::Notice::ContainerCount::One(),
				Common::Notice::ContainerCount::Zero(),
			))
		},

		false => {
			println!("  fail\t{}\t{} files", Name, Offenders.len());

			for At in Offenders.iter().take(5) {
				println!("         {}", At.display());

				for Line in crate::Test::Telemetry::Match::Lines::Fn(At) {
					println!("             {}", Line);
				}
			}

			Ok((
				Common::Notice::ContainerCount::One(),
				Common::Notice::ContainerCount::One(),
			))
		},
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Walk::Entry::WalkEntryRow as Entry;
