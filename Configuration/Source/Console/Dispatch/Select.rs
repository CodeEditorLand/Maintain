//! # Console::Dispatch::Select: switch the active composition, reduce rails
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `select`
//!   Console command: switch the active composition, reduce rails.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Switch the active composition, reduce rails.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: select <composition>");

		return Ok(());
	}

	let Compositions = Store::Composition::Read(&Path)?;

	if !Compositions.iter().any(|Each| Each.ID == Words[1]) {
		println!("composition `{}` is absent", Words[1]);

		return Ok(());
	}

	let mut Rows = M!(Store::Selection::Read(&Path) |> Default);

	if Rows.is_empty() {
		Rows = Store::Selection::Defaults();
	}

	for Each in Rows.iter_mut() {
		if Each.ID == "Active" {
			Each.Composition = Words[1].to_string();
		}
	}

	Store::Selection::Write(&Path, &Rows)?;

	let Capabilities = Store::Capability::Read(&Path)?;

	let Routes = Store::Route::Read(&Path)?;

	let Existing = M!(Store::Rail::Read(&Path) |> Default);

	let (Rails, Touches) = Store::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		Words[1],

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
		"selected {} \\ {} rail(s), {} touch(es)",

		Words[1],

		Rails.len(),

		Touches.len()
	);

	Ok(())
}
