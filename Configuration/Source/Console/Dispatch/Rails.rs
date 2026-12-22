//! # Console::Dispatch::Rails: reduce rails for the active selection (writes rails + touches)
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

use std::path::Path;

/// Reduce rails for the active selection (writes rails + touches).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Active = Store::Selection::Active(&Path)?;

	let Capabilities = Store::Capability::Read(&Path)?;

	let Compositions = Store::Composition::Read(&Path)?;

	let Routes = Store::Route::Read(&Path)?;

	let Existing = M!(Store::Rail::Read(&Path) |> Default);

	let (Rails, Touches) = Store::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&Existing,
	)?;

	Store::Rail::Write(&Path, &Rails)?;

	Store::Rail::Write_Touches(&Path, &Touches)?;

	let Digest = Projective::File::Digest_Of(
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

	let _ =
		Store::Reduction::Append(&Path, "Rail::Reduce", &Digest, &Touch_Keys);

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
