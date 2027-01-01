//! # CLI::Run::Planning::Resolve: Rank the node-side services a fact declares: the substitution queue.
//!
//! ## Contract
//!
//! - `Fn(<Facts>) -> Type<()>`: the `Resolve` verb: Rank the node-side services
//!   a fact declares: the substitution queue.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Rank the node-side services a fact declares: the substitution queue.
pub fn Fn(Facts: Option<String>) -> ErrorResultType<()> {
	let Facts = Facts.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Resolve needs --Facts <services.json>",
		))
	})?;

	let Queue =
		::Resolve::Fn::Fn(std::path::Path::new(&Facts)).map_err(|Each| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(format!(
				"{Each}"
			))
		})?;

	println!("resolved {} candidate(s) on the node side", Queue.len());

	for (At, Each) in Queue.iter().enumerate() {
		println!(
			"{:>3}  {:<44} {:>4} dependent(s)  {}",
			At + 1,
			Each.ID,
			Each.Dependents,
			Each.Module
		);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
