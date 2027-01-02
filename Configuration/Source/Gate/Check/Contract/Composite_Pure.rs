//! # Gate::Check::Contract::Reports::Composite_Pure: Check coordinate join, delta reverse, seal verify and level depth.
//!
//! ## Contract
//!
//! - `Fn`: Check coordinate join, delta reverse, seal verify and level depth.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Check coordinate join, delta reverse, seal verify and level depth.
pub fn Fn() -> Result<(), String> {
	let Coordinate =
		Composite::Foundation::Coordinate::Coordinate::Parse::Fn("Core/Seal");

	Composite::Foundation::Coordinate::Coordinate::Validate::Fn(&Coordinate)?;

	if Composite::Foundation::Coordinate::Coordinate::Text::Fn(
		&Composite::Foundation::Coordinate::Coordinate::Join::Fn(
			&Coordinate,
			"Gate",
		),
	) != "Core/Seal/Gate"
	{
		return Err(String::from("coordinate join is wrong"));
	}

	if Composite::Foundation::Delta::Delta::DeltaDelta::Added(1).Reverse()
		!= Composite::Foundation::Delta::Delta::DeltaDelta::Removed(1)
	{
		return Err(String::from("delta reverse is wrong"));
	}

	let Digest = Composite::Foundation::Seal::Digest_Of::Fn("gate");

	M!(Guard(
		Composite::Foundation::Seal::Verify::Fn("gate", &Digest),
		String::from("seal verify failed")
	));

	if Composite::Structure::Level::Level::LevelLevelEnum::Composite.Depth()
		!= 0
	{
		return Err(String::from("level depth is wrong"));
	}

	Ok(())
}
