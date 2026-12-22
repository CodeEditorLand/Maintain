//! # CLI::Run::Derive: Project one upstream module into the behavioural IR a consumer reads.
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Out>, <Revision>, <Type>, <Dependency>, <DryRun>) ->
//!   Type<()>`: the `Derive` verb: Project one upstream module into the
//!   behavioural IR a consumer reads.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Project one upstream module into the behavioural IR a consumer reads.
pub fn Fn(
	Source:String,

	Out:String,

	Revision:Option<String>,

	Type:String,

	Dependency:Vec<String>,

	DryRun:bool,
) -> Type<()> {

	let LandRoot = Root::Fn()?;

	crate::Derive::Run::Fn(
		&LandRoot,

		&Source,

		&Out,

		Revision.as_deref(),

		&Type,

		&Dependency,

		DryRun,
	)
}
