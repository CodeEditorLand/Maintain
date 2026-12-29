//! # CLI::Run::Knowledge::Store::Workaround: Declare the workaround rows Maintain authors into the store.
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Type<()>`: the `Workaround` verb: Declare the workaround
//!   rows Maintain authors into the store.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Declare the workaround rows Maintain authors into the store.
pub fn Fn(Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let (Count, Obligations) =
		crate::Knowledge::Workaround::Fn::Fn(std::path::Path::new(&Store))
			.map_err(::Generator::Runtime::Error::Enum::Knowledge)?;

	println!(
		"workarounds	{Count} written, obligations	{Obligations} \
		 written"
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
