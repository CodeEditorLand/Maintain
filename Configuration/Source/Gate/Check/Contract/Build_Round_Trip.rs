//! # Gate::Check::Contract::RoundTrip::Build_Round_Trip: Round-trip a build record through text and require equal text and digest.
//!
//! ## Contract
//!
//! - `Fn`: Round-trip a build record through text and require equal text and
//!   digest.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip a build record through text and require equal text and digest.
pub fn Fn() -> Result<(), String> {
	let mut Build = Compositional::Build::Build::BuildBuild::New();

	Build
		.Watch("Cargo.toml")
		.Watch_Env("LAND")
		.Set("KEY", "VALUE")
		.Flag("alpha")
		.Value("mode", "fast")
		.Check(&Compositional::Cfg::Capability::Capability_Name::Fn("gate"))
		.Warn("gate build");

	Build.Validate()?;

	let Parsed = Compositional::Build::Build::BuildBuild::Parse(&Build.Text())
		.map_err(|Why| Why)?;

	match Parsed.Text() == Build.Text() && Parsed.Digest() == Build.Digest() {
		true => Ok(()),

		false => Err(String::from("build record did not round-trip")),
	}
}
