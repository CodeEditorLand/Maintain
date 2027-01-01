//! # Console::Dispatch::Row::Mined: Mined motif rows: motif, count, modules, sample, claimed
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `mined`
//!   Console command: Mined motif rows: motif, count, modules, sample, claimed.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Mined motif rows: motif, count, modules, sample, claimed.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Filter = Words.get(1).cloned();

	let Rows = M!(Store::Knowledge::Mined::Read(&Path) |> Default);

	println!("{} motif(s)", Rows.len());

	for Each in Rows.iter().filter(|Each| {
		match &Filter {
			Some(Needle) => Each.Motif.contains(&Needle[..]),

			None => true,
		}
	}) {
		println!(
			"{:<32} count={} modules={} claimed={} sample={}",
			Each.Motif, Each.Count, Each.Modules, Each.Claimed, Each.Sample
		);
	}

	Ok(())
}

use std::path::Path;
