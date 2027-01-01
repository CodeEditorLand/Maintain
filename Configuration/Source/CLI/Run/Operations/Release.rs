//! # CLI::Run::Operations::Release: Plan or write a release: the version, its crates and its notes.
//!
//! ## Contract
//!
//! - `Fn(<Version>, <From>, <To>, <DryRun>, <Apply>) -> Type<()>`: the
//!   `Release` verb: Plan or write a release: the version, its crates and its
//!   notes.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Plan or write a release: the version, its crates and its notes.
pub fn Fn(
	Version:String,

	From:Option<String>,

	To:Option<String>,

	DryRun:bool,

	Apply:bool,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	::Release::Plan::Fn(
		&LandRoot,

		&Version,

		From.as_deref(),

		To.as_deref(),

		DryRun,

		Apply,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
