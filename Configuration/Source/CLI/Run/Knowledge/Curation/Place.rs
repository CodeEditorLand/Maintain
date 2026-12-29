//! # CLI::Run::Knowledge::Curation::Place: Apply the declared build placements whose regime is active.
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Type<()>`: the `Place` verb: Apply the declared build
//!   placements whose regime is active.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Apply the declared build placements whose regime is active.
pub fn Fn(Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Count =
		crate::Knowledge::Placement::Fn::Fn(std::path::Path::new(&Store))
			.map_err(::Generator::Runtime::Error::Enum::Knowledge)?;

	println!("placements	{Count} applied");

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
