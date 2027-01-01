//! # Build::Driver::CLI::Compile::Cargo: the one bounded Cargo child invocation
//!
//! ## Contract
//!
//! - `Fn(Root, Arguments, Environment, Source) -> Type<()>`: run one `cargo`
//!   child with `Arguments` from `Root`, merging `Environment` and the one
//!   resolved `CARGO_BUILD_JOBS` (`Hosted::Execution::Worker::Cargo_Jobs_From`,
//!   so an explicit profile value wins over the memory-aware default), measure
//!   the child under `Maintain.Cargo` and refuse a non-zero exit.
//! - `MUST` be the one cargo invocation for the build driver's bounded helper
//!   binaries (`Rest`, `Air`): one bounded child per build keeps the build
//!   lease single-builder and every helper resolves the same workspace dev
//!   profile and feature identity.
//!
//! ## Limits
//!
//! - Does not resolve features, profiles or arguments; callers own them.

/// Run one bounded `cargo` child for a build helper binary.
///
/// # Errors
///
/// Returns `Enum::Command` when the child cannot be started or exits non-zero.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Arguments:&[String],

	Environment:&BBTreeMap<String, String>,

	Source:&str,
) -> ErrorResultType<()> {

	let Jobs = Hosted::Execution::Worker::Cargo_Jobs_From(
		Environment.get("CARGO_BUILD_JOBS").map(String::as_str),
	)
	.to_string();

	let mut Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Pairs.push(("CARGO_BUILD_JOBS", Jobs.as_str()));

	let Argument_Refs:Vec<&str> =
		Arguments.iter().map(String::as_str).collect();

	let Code = ::Runtime::Command::Stream::Measured(
		"Maintain.Cargo",

		Source,

		"cargo",

		&Argument_Refs,

		Root,

		&Pairs,
	)
	.map_err(|Cause| {
		RuntimeErrorEnum::Command(format!("cargo build ({Source}): {Cause}"))
	})?;

	if Code != 0 {
		return Err(RuntimeErrorEnum::Command(format!(
			"cargo build ({Source}) exited {Code}"
		)));
	}

	Ok(())
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
