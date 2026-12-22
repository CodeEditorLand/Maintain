//! # CLI::Run::Integration: Print the branch state every integration decision reads.
//!
//! ## Contract
//!
//! - `Fn(<Apply>) -> Type<()>`: the `Integration` verb: Print the branch state
//!   every integration decision reads.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Print the branch state every integration decision reads.
pub fn Fn(Apply:bool) -> Type<()> {

	let LandRoot = Root::Fn()?;

	crate::Integration::Fn(&LandRoot, Apply)
}
