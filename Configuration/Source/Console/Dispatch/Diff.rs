//! # Console::Dispatch::Diff: rails + manifest + keys drift against the reducer
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `diff` Console
//!   command: rails + manifest + keys drift against the reducer.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Rails + manifest + keys drift against the reducer.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Active = Store::Selection::Active(&Path)?;

	let Capabilities = Store::Capability::Read(&Path)?;

	let Compositions = Store::Composition::Read(&Path)?;

	let Routes = Store::Route::Read(&Path)?;

	let Rails = M!(Store::Rail::Read(&Path) |> Default);

	let (Expected, _) = Store::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&Rails,
	)?;

	let mut Drift = 0;

	for One in &Expected {
		match Rails.iter().find(|Each| Each.ID == One.ID) {
			Some(Found) if Found.State == One.State => {},

			Some(Found) => {
				println!("~ {} {} -> {}", One.ID, Found.State, One.State);

				Drift += 1;
			},

			None => {
				println!("+ {} {}", One.ID, One.State);

				Drift += 1;
			},
		}
	}

	let Manifests = M!(Store::Manifest::Read(&Path) |> Default);

	match Compositions.iter().find(|Each| Each.ID == Active.Composition) {
		Some(Composition) => {
			let (Fresh, _) = Store::Rail::Reduce(
				&Capabilities,

				&Compositions,

				&Routes,

				&Composition.ID,

				&[],
			)?;

			let Expected_Manifest = Store::Manifest::Derive_From_Rails(
				Composition,

				&Fresh,

				&Capabilities,

				&Routes,
			);

			match Manifests
				.iter()
				.find(|Each| Each.Composition == Composition.ID)

			{
				Some(Found) if *Found == Expected_Manifest => {},

				_ => {
					println!("~ manifest {} stale", Composition.ID);

					Drift += 1;
				},
			}
		},

		None => {},
	}

	let Stored = M!(Store::Key::Read(&Path) |> Default);

	let Derived = M!(Store::Key::Collect(&Path) |> Default);

	let Stored_Keys:bbtree::unsync::BBTreeSet<String> =
		Stored.iter().map(|Each| Each.Key()).collect();

	let Derived_Keys:bbtree::unsync::BBTreeSet<String> =
		Derived.iter().map(|Each| Each.Key()).collect();

	let Key_Drift = Stored_Keys.symmetric_difference(&Derived_Keys).count();

	if Key_Drift > 0 {
		println!("~ keys drift {} (missing or stale keys)", Key_Drift);

		Drift += Key_Drift;
	}

	println!("diff {}: {} drift(s)", Active.Composition, Drift);

	Ok(())
}
