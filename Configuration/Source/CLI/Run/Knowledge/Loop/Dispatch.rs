//! # CLI::Run::Knowledge::Loop::Dispatch: Run the producer builds the claims say are needed, until they settle.
//!
//! ## Contract
//!
//! - `Fn(<Cap>, <Store>) -> Type<()>`: the `Dispatch` verb: Run the producer
//!   builds the claims say are needed, until they settle.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the producer builds the claims say are needed, until they settle.
pub fn Fn(Cap:u32, Store:Option<String>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Outcome =
		crate::Knowledge::Dispatch::Fn::Fn(std::path::Path::new(&Store), Cap)
			.map_err(::Generator::Runtime::Error::Enum::Knowledge)?;

	println!(
		"dispatch	{} round(s), {} producer(s) ran, {} claim(s) waiting",
		Outcome.Rounds,
		Outcome.Ran.len(),
		Outcome.Waiting.len()
	);

	println!("  round    {} settled={}", Outcome.Round, Outcome.Settled);

	for Each in &Outcome.Ran {
		println!("  ran      {Each}");
	}

	for Each in &Outcome.Waiting {
		println!("  waiting  {Each}");
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
