//! # Gate::Check::State::Cfg_Round_Trip: Round-trip a cfg set through validation, text and parse.
//!
//! ## Contract
//!
//! - `Fn`: Round-trip a cfg set through validation, text and parse.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Round-trip a cfg set through validation, text and parse.
pub fn Fn() -> Result<(), String> {

	let mut Set = Compositional::Cfg::Cfg::Struct::New();

	Set.Flag("alpha").Value("mode", "fast");

	Set.Validate()?;

	match Compositional::Cfg::Cfg::Struct::Parse(&Set.Text())? == Set {
		true => Ok(()),

		false => Err(String::from("cfg did not round-trip")),
	}
}
