//! # Test::Scenario::Report::Markdown: render one scenario report as Markdown
//!
//! ## Contract
//!
//! - `Render(&Document) -> String`: renders the generic scenario-runner
//!   Markdown table: title, scenario line, generated timestamp, verdict line
//!   and one table row per step, exactly like the external Node
//!   `renderMarkdownReport`.
//! - A step error replaces the detail with the first error line; pipes are
//!   escaped and the detail is bounded to 300 characters.
//! - `MUST` stay dependency-free (`std` only) so the renderer can be tested
//!   from an extracted harness and reused by any report writer.
//!
//! ## Limits
//!
//! - Presentation only: it never re-evaluates a verdict or re-counts results.

/// One rendered step row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {

	/// Step title.
	pub Title:String,

	/// Report status spelling.
	pub Status:String,

	/// Step duration in milliseconds.
	pub Duration_Milliseconds:u64,

	/// Optional detail text.
	pub Detail:Option<String>,

	/// Optional error text.
	pub Error:Option<String>,
}

/// The fields the Markdown renderer needs from one report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {

	/// Scenario title.
	pub Title:String,

	/// Scenario identifier.
	pub ID:String,

	/// Adapter family.
	pub Adapter:String,

	/// Generated timestamp.
	pub Generated_At:String,

	/// Verdict spelling (`PASS` or `FAIL`).
	pub Verdict:String,

	/// Passed step count.
	pub Passed:usize,

	/// Total step count.
	pub Total:usize,

	/// Failed step count.
	pub Failed:usize,

	/// Errored step count.
	pub Errored:usize,

	/// Skipped step count.
	pub Skipped:usize,

	/// Step results in report order.
	pub Results:Vec<Entry>,
}

/// Renders one scenario report as Markdown.
pub fn Render(Value:&Document) -> String {

	let mut Lines:Vec<String> = Vec::new();

	Lines.push(format!("# Scenario report — {}", Value.Title));

	Lines.push(String::new());

	Lines.push(format!(
		"- Scenario: `{}` (adapter: {})",

		Value.ID, Value.Adapter
	));

	Lines.push(format!("- Generated: {}", Value.Generated_At));

	Lines.push(format!(
		"- Verdict: **{}** — {}/{} passed, {} failed, {} errored, {} skipped",

		Value.Verdict,

		Value.Passed,

		Value.Total,

		Value.Failed,

		Value.Errored,

		Value.Skipped
	));

	Lines.push(String::new());

	Lines.push(String::from("| Step | Status | Duration (ms) | Detail |"));

	Lines.push(String::from("|---|---|---|---|"));

	for Result in &Value.Results {
		let Raw = if let Some(Error) = &Result.Error {
			Error.split(['\r', '\n']).next().unwrap_or("").to_string()
		} else if let Some(Detail) = &Result.Detail {
			Detail.clone()
		} else {
			String::new()
		};

		let Escaped = Raw.replace('|', "\\|");

		let Detail:String = Escaped.chars().take(300).collect();

		Lines.push(format!(
			"| {} | {} | {} | {} |",

			Result.Title, Result.Status, Result.Duration_Milliseconds, Detail
		));
	}

	Lines.push(String::new());

	Lines.join("\n")
}
