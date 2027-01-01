//! # Template::Index::Fn: render the index layout from the Element cards

/// Render the index layout from the Element cards, in arrival order.
///
/// # Errors
///
/// Returns the error from `Template::Render::Fn` when the view cannot be
/// resolved.
pub fn Fn(Cards: &[(String, String)]) -> Result<String, String> {
	let cx = Cx::new();

	let mut Lines: Vec<String> = Vec::new();

	Lines.push(String::from(super::Heading::Const));

	let Columns = super::Columns::Const;

	let Separator = format!("|{}\n", " --- |".repeat(Columns));

	for (Index, Chunk) in Cards.chunks(Columns).enumerate() {
		let mut Cells: Vec<String> =
			Chunk.iter().map(|Cell| Cell.1.clone()).collect();

		let mut Widths: Vec<usize> =
			Cells.iter().map(|Cell| Cell.chars().count()).collect();

		for _ in Chunk.len()..Columns {
			Cells.push(String::new());

			Widths.push(0);
		}

		Lines.push(Hosted::Line::End::Fn(&Hosted::Markdown::Table::Row::Fn(
			&Cells, &Widths,
		)));

		if Index == 0 {
			Lines.push(Separator.clone());
		}
	}

	super::super::Render::Fn(view! {
		for Line in Lines {
			(Unescaped::new_unchecked(Line))
		}
	})
}

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};
