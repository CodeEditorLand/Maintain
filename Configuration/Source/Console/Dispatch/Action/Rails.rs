//! # Console::Dispatch::Action::Rails: reduce rails for the active selection (writes rails + touches)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `rails`
//!   Console command: reduce rails for the active selection (writes rails +
//!   touches).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Reduce rails for the active selection (writes rails + touches).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Active = Store::Contract::Selection::Active::Fn(&Path)?;

	let Capabilities = Store::Contract::Capability::Read(&Path)?;

	let Compositions = Store::Contract::Composition::Read(&Path)?;

	let Routes = Store::Contract::Route::Read(&Path)?;

	let Existing = M!(Store::Flow::Rail::Read(&Path) |> Default);

	let (Rails, Touches) = Store::Flow::Rail::Reduce::Fn(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&Existing,
	)?;

	Store::Flow::Rail::Write(&Path, &Rails)?;

	Store::Flow::Rail::Write_Touches::Fn(&Path, &Touches)?;

	let Digest = Projective::File::Digest_Of::Fn(
		&Rails
			.iter()
			.map(|Each| format!("{}={}", Each.ID, Each.State))
			.collect::<Vec<_>>()
			.join(";"),
	);

	let Touch_Keys:Vec<String> = Touches
		.iter()
		.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
		.collect();

	let _ = Store::Flow::Reduction::Append::Fn(
		&Path,

		"Rail::Reduce",

		&Digest,

		&Touch_Keys,
	);

	println!(
		"{} rail(s), {} touch(es) for {}",

		Rails.len(),

		Touches.len(),

		Active.Composition
	);

	for Each in Rails.iter().filter(|Each| Each.State == "On").take(16) {
		println!("  {} = {} #{}", Each.ID, Each.State, Each.Seq);
	}

	Ok(())
}

use std::path::Path;
