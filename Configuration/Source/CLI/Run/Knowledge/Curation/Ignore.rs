//! # CLI::Run::Knowledge::Curation::Ignore: Record an `Ignore` decision for a mined motif and claim it.
//!
//! ## Contract
//!
//! - `Fn(<Motif>, <Why>, <Store>) -> Type<()>`: the `Ignore` verb: Record an
//!   `Ignore` decision for a mined motif and claim it.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Record an `Ignore` decision for a mined motif and claim it.
pub fn Fn(
	Motif: String,

	Why: String,

	Store: Option<String>,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	match ::Mine::Ignore::Fn(std::path::Path::new(&Store), &Motif, &Why) {
		Ok(Text) => {
			println!("{Text}");

			Ok(())
		},

		Err(Why) => {
			Err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(Why))
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
