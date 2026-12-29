//! # CLI::Run::Knowledge::Curation::Pages: Build Sky and publish its Pages artefact: ask, poll, build, publish.
//!
//! ## Contract
//!
//! - `Fn(<Variant>, <Store>) -> Type<()>`: the `Pages` verb: Build Sky and
//!   publish its Pages artefact: ask, poll, build, publish.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Build Sky and publish its Pages artefact: ask, poll, build, publish.
pub fn Fn(Variant:String, Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Summary = crate::Knowledge::Pages::Fn::Fn(
		&LandRoot,
		std::path::Path::new(&Store),
		&Variant,
	)
	.map_err(::Generator::Runtime::Error::Enum::Knowledge)?;

	println!("{Summary}");

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
