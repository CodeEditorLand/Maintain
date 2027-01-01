//! # CLI::Run::Knowledge::Loop::Explore: Run one loop round: compute the input digest and state hash, append a Round row.
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Type<()>`: the `Explore` verb: Run one loop round: compute
//!   the input digest and state hash, append a Round row.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run one loop round: compute the input digest and state hash, append a Round
/// row.
pub fn Fn(Store:Option<String>) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Row = Store::Flow::Round::Advance::Fn(std::path::Path::new(&Store))
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?;

	println!(
		"round {} input={} state={} settled={}",

		Row.Round, Row.Input, Row.State, Row.Settled
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
