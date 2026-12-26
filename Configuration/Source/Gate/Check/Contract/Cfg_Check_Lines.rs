//! # Gate::Check::Contract::Cfg_Check_Lines: Round-trip two cfg flags through `Check_Text` and `Parse_Check`.
//!
//! ## Contract
//!
//! - `Fn`: Round-trip two cfg flags through `Check_Text` and `Parse_Check`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip two cfg flags through `Check_Text` and `Parse_Check`.
pub fn Fn() -> Result<(), String> {

	let mut Set = Compositional::Cfg::Cfg::Struct::New();

	Set.Flag("alpha").Flag("beta");

	let Parsed =
		Compositional::Cfg::Cfg::Struct::Parse_Check(&Set.Check_Text())?;

	match Parsed.Len() == 2 && Parsed.Has("alpha") && Parsed.Has("beta") {
		true => Ok(()),

		false => Err(String::from("check lines did not parse back")),
	}
}
