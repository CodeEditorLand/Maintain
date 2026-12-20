//! # Template::Index: the Element index layout
//!
//! ## Contract
//!
//! - `Fn(<Cards>) -> Result<String, String>`: renders the `Index/Heading.md`
//!   heading followed by a Markdown table with `Columns` cards per row, padded
//!   with empty cells, in the order the cards arrive, then resolves it through
//!   `Template::Render::Fn`.
//! - `MUST` read the heading source from `Index/Heading.md` through
//!   `include_str!`; this module only lays out rows and cells (mechanism:
//!   `include_str!` + `view!`).
//! - `MUST` keep every row exactly `Columns` cells wide; the last row is padded
//!   with empty cells (mechanism: fill loop).
//! - Refuses a card that is not already rendered text: cells arrive as
//!   `(String, String)` and are inserted verbatim (mechanism: type and
//!   `Unescaped`).
//!
//! ## Limits
//!
//! - Does not sort or order the cards; the caller's arrival order is kept.
//! - Does not write the index; `Run` owns the save.
//! - Does not validate the Markdown or the cell content.

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

/// The index heading source.
const Heading:&str = include_str!("Index/Heading.md");

/// How many cards one row of the index holds.
const Columns:usize = 4;

/// Render the index layout from the Element cards, in arrival order.
///
/// # Errors
///
/// Returns the error from `Template::Render::Fn` when the view cannot be
/// resolved.
pub fn Fn(Cards:&[(String, String)]) -> Result<String, String> {

	let cx = Cx::new();

	let mut Lines:Vec<String> = Vec::new();

	Lines.push(String::from(Heading));

	let Separator = format!("|{}\n", " --- |".repeat(Columns));

	for (Index, Chunk) in Cards.chunks(Columns).enumerate() {
		let mut Cells:Vec<String> =
			Chunk.iter().map(|Cell| Cell.1.clone()).collect();

		let mut Widths:Vec<usize> =
			Cells.iter().map(|Cell| Cell.chars().count()).collect();

		for _ in Chunk.len()..Columns {
			Cells.push(String::new());

			Widths.push(0);
		}

		let Row = Hosted::Line::End(&Hosted::Markdown::Row(&Cells, &Widths));

		Lines.push(Row);

		if Index == 0 {
			Lines.push(Separator.clone());
		}
	}

	let Body = view! {
		for Line in Lines {
			(Unescaped::new_unchecked(Line))
		}
	};

	super::Render::Fn(Body)
}
