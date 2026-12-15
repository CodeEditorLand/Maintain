//! # Template::Index: the Element index layout
//!
//! ## What this is
//!
//! The one layout the Element index targets share: a Markdown table whose
//! rows hold `Columns` rendered cards each, in the order the cards arrive.
//!
//! ## Why it exists
//!
//! An Element's template owns its own entry; the arrangement of entries is
//! Maintain's, not the Element's. Keeping the layout here means a change to
//! the grid is one file, and every Element's card flows through it without a
//! per-Element edit.
//!
//! ## What it refuses
//!
//! - A short row: the last row is padded to `Columns`, so the table stays
//!   well-formed whatever the Element count.
//! - A cell that is not already rendered: cards arrive as text, so the layout
//!   cannot re-enter a template and disagree with the registry's render.
//! - A second writer: the layout returns text; `Run` owns the save.

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

/// How many cards one row of the index holds.
const Columns:usize = 4;

/// Render the index layout from the Element cards, in name order.
pub fn Fn(Cards:&[(String, String)]) -> Result<String, String> {
	let cx = Cx::new();

	let mut Lines:Vec<String> = Vec::new();

	Lines.push(String::from("## Element\n\n"));

	for (Index, Chunk) in Cards.chunks(Columns).enumerate() {
		let mut Row = String::from("|");

		for Cell in Chunk {
			Row.push_str(&format!(" {} |", Cell.1));
		}

		for _ in Chunk.len()..Columns {
			Row.push_str("  |");
		}

		Row.push('\n');

		Lines.push(Row);

		if Index == 0 {
			Lines.push(String::from("| --- | --- | --- | --- |\n"));
		}
	}

	let Body = view! {
		for Line in Lines {
			(Unescaped::new_unchecked(Line))
		}
	};

	super::Render::Fn(Body)
}
