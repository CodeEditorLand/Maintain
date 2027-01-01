//! # Mine::Rank: rank a motif by declaration likelihood
//!
//! ## Contract
//!
//! - `Fn(<Motif>) -> u8`: rank declaration-shaped motifs first (0), `create*`
//!   second (1), others last (2).
//! - `MUST` rank declaration-shaped motifs before `create*` (mechanism: the
//!   prefix list checked before the `create` branch).
//!
//! ## Limits
//!
//! - Case-insensitive prefix match only; it does not inspect the call site.

/// Rank a motif by how likely it names a declaration surface: `register*`,
/// `define*`, `declare*`, `contribute*`, `provide*`, `appendMenu*` first,
/// `create*` second, everything else last.
pub fn Fn(Motif: &str) -> u8 {

	let Lower = Motif.to_lowercase();

	if ["register", "define", "declare", "contribute", "provide", "appendmenu"]
		.iter()
		.any(|Each| Lower.starts_with(*Each))

	{
		0
	} else if Lower.starts_with("create") {
		1
	} else {
		2
	}
}
