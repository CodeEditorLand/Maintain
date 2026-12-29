//! # CLI::Run::Knowledge::Curation::Promote: Promote an admitted `FactKind` candidate into a `FactKind` row and claim its mined motif.
//!
//! ## Contract
//!
//! - `Fn(<ID>, <Store>) -> Type<()>`: the `Promote` verb: Promote an admitted
//!   `FactKind` candidate into a `FactKind` row and claim its mined motif.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Promote an admitted `FactKind` candidate into a `FactKind` row and claim its
/// mined motif.
pub fn Fn(ID:String, Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	match crate::Mine::Promote::Fn(std::path::Path::new(&Store), &ID) {
		Ok(Text) => {
			println!("{Text}");

			Ok(())
		},

		Err(Why) => Err(::Generator::Runtime::Error::Enum::Knowledge(Why)),
	}
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
