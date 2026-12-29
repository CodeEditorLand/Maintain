//! # CLI::Run::Knowledge::Store::Duplicates: Report digests claimed by more than one key: two names for one thing.
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Type<()>`: the `Duplicates` verb: Report digests claimed
//!   by more than one key: two names for one thing.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Report digests claimed by more than one key: two names for one thing.
pub fn Fn(Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Groups =
		crate::Knowledge::Duplicate::Fn::Fn(std::path::Path::new(&Store))
			.map_err(::Generator::Runtime::Error::Enum::Knowledge)?;

	if Groups.is_empty() {
		println!("no duplicate digests: every artefact has its own bytes");

		return Ok(());
	}

	println!("{} digest(s) claimed more than once", Groups.len());

	for Each in &Groups {
		println!("  {}  {}", Each.Digest, Each.Keys.join(" = "));
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
