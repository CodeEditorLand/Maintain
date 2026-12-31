//! # CLI::Run::Generate::Derive: Project one upstream module into the behavioural IR a consumer reads.
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Out>, <Revision>, <Type>, <Dependency>, <DryRun>) ->
//!   Type<()>`: the `Derive` verb: Project one upstream module into the
//!   behavioural IR a consumer reads.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Project one upstream module into the behavioural IR a consumer reads.
pub fn Fn(
	Source:String,

	Out:String,

	Revision:Option<String>,

	Type:String,

	Dependency:Vec<String>,

	DryRun:bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	::DeriveRun::Run::Entry::Fn::Fn(
		&LandRoot,
		&Source,
		&Out,
		Revision.as_deref(),
		&ErrorResultType,
		&Dependency,
		DryRun,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
