//! # CLI::Run::Knowledge::Curation::Triage: Triage every unclaimed mined motif: record an `Ignore` decision for each and claim it.
//!
//! ## Contract
//!
//! - `Fn(<Why>, <Store>) -> Type<()>`: the `Triage` verb: Triage every
//!   unclaimed mined motif: record an `Ignore` decision for each and claim it.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Triage every unclaimed mined motif: record an `Ignore` decision for each and
/// claim it.
pub fn Fn(Why: String, Store: Option<String>) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	match ::Mine::Triage::Fn(std::path::Path::new(&Store), &Why) {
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
