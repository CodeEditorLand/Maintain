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
pub fn Fn(Store:Option<String>, Publish:bool, Run:bool) -> Type<()> {
	match (Publish, Run) {
		(true, _) | (_, true) => {
			let LandRoot = Root::Fn::Fn()?;

			match Run {
				true => crate::Viewer::Publish::Run::Fn(&LandRoot),

				false => crate::Viewer::Publish::Fn::Fn(&LandRoot),
			}
			.map_err(::Generator::Runtime::Error::Enum::Refused)
		},

		(false, false) => {
			crate::Console::Fn(Store)
				.map_err(::Generator::Runtime::Error::Enum::Refused)?;

			Ok(())
		},
	}
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
