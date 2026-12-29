//! # CLI::Run::Knowledge::Loop::Eval: Evaluate a held-out split: no session on both sides, every eval session a contiguous turn chain with recorded digests.
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Store>) -> Type<()>`: the `Eval` verb: Evaluate a held-out
//!   split: no session on both sides, every eval session a contiguous turn
//!   chain with recorded digests.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Evaluate a held-out split: no session on both sides, every eval session a
/// contiguous turn chain with recorded digests.
pub fn Fn(Out:Option<String>, Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Dir = match Out {
		Some(Path) => std::path::PathBuf::from(Path),

		None => LandRoot.join("Target").join("Sessions"),
	};

	match crate::Mine::Eval::Fn(&Dir) {
		Ok(Text) => {
			println!("{Text}");

			Ok(())
		},

		Err(Why) => Err(::Generator::Runtime::Error::Enum::Knowledge(Why)),
	}
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
