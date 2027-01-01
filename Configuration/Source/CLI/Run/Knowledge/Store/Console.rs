//! # CLI::Run::Knowledge::Store::Console: Live Console over the Knowledge store: query facts, rails, machines; insert machines; advance reducers as you develop.
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Publish>, <Run>) -> Type<()>`: the `Console` verb: Live
//!   Console over the Knowledge store: query facts, rails, machines; insert
//!   machines; advance reducers as you develop.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Live Console over the Knowledge store: query facts, rails, machines; insert
/// machines; advance reducers as you develop.
pub fn Fn(
	Store: Option<String>,

	Publish: bool,

	Run: bool,
) -> ErrorResultType<()> {
	match (Publish, Run) {
		(true, _) | (_, true) => {
			let LandRoot = Root::Fn::Fn()?;

			match Run {
				true => ::Viewer::Publish::Run::Fn(&LandRoot),

				false => ::Viewer::Publish::Fn::Fn(&LandRoot),
			}
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)
		},

		(false, false) => {
			crate::Console::Fn(Store).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			Ok(())
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
