//! # Validate::Check::Connective_Match_Arms: hand-written match arms must not duplicate declared table rows
//!
//! ## Contract
//!
//! - `Find_Duplicates(<Source>)` parses one Rust source through the shared
//!   `crate::Validate::Rust_Source` token stream, collects the string-literal
//!   row keys declared by `Lookup!`/`Trigger!`/`Routes!`/`Keyed!` `Rows: { ...
//!   }` blocks, and reports every hand-written match-arm string literal that
//!   repeats a declared row, with the arm line and the row line.
//! - A hand-written arm MUST NOT restate a literal declared in a table; a key
//!   literal belongs in one place per file, so a hand-written arm beside a
//!   declared row is drift.
//! - `Run(Options)` scans every `.rs` source under `Substrate/` and `Element/`
//!   (skipping `Target`, `Dependency`, `node_modules`, `Documentation`, `dist`
//!   and `build`), reports one `Error` per duplicate naming the relative path,
//!   line, literal and row line, and reports the read/lex failures instead of
//!   skipping a file silently.
//! - `MUST` be read-only; it never writes or regenerates.
//!
//! ## Limits
//!
//! - Token-level scan: it checks string-literal arm patterns at arm start
//!   (`"lit" =>` or `"a" | "b" =>`); guards and complex patterns are recognised
//!   only as far as `At_Arrow` allows.
//! - Comments and `#[doc = ...]` attributes are dropped by the tokenizer, so
//!   examples in documentation never count as declared rows or arms.
//! - Files without the `Rows` token are not tokenized; they cannot declare a
//!   row key.

/// One hand-written match arm literal that duplicates a declared table row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match_Arm_Duplicate {
	/// Literal text restated by the hand-written arm.
	pub Literal: String,

	/// 1-based line of the hand-written arm literal.
	pub Line: usize,

	/// 1-based line of the declared table row literal.
	pub Row_Line: usize,
}

/// Report hand-written match arms that duplicate declared table rows across
/// `Substrate/` and `Element/`.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("connective-match-arms");

	let Settings = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Scanned = 0usize;

	let mut Failures: Vec<String> = Vec::new();

	let mut Hits: Vec<String> = Vec::new();

	for Tree in ["Substrate", "Element"] {
		for File in Walk(&Root.join(Tree), &Settings) {
			let Relative = Relative_To(&Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

			let Text = match Read_Text(&File) {
				Ok(Text) => Text,

				Err(Why) => {
					Failures.push(Why);

					continue;
				},
			};

			Scanned += 1;

			// A declared row key requires the `Rows` ident; files without it
			// cannot carry a table row or a duplicate of one.
			if !Text.contains("Rows") {
				continue;
			}

			let Duplicates = match Find_Duplicates(&Text) {
				Ok(Duplicates) => Duplicates,

				Err(Why) => {
					Failures.push(format!("{Relative}: {Why}"));

					continue;
				},
			};

			for Each in Duplicates {
				Hits.push(format!(
					"{Relative}:{}: hand-written match arm literal `{}` duplicates the declared table row at line {}",

					Each.Line,

					Each.Literal,

					Each.Row_Line
				));
			}
		}
	}

	for Why in &Failures {
		Out.Error("readable", Why);
	}

	for Hit in &Hits {
		Out.Error("match-arm-duplicate", Hit);
	}

	if Hits.is_empty() {
		Out.Pass(
			"match-arm-duplicate",

			&format!("{Scanned} Rust source file(s) scanned; no hand-written match arm duplicates a declared table row"),
		);
	}

	Out
}

/// Every duplicate in one Rust source file.
pub fn Find_Duplicates(
	Source: &str,
) -> Result<Vec<Match_Arm_Duplicate>, String> {
	let Tokens = crate::Validate::Rust_Source::Tokenize(Source)?;

	let (Rows, Marked) = Collect_Tables(&Tokens);

	let mut Declared: BBTreeMap<String, usize> = BBTreeMap::new();

	for (Literal, Line) in Rows {
		Declared.entry(Literal).or_insert(Line);
	}

	let mut Duplicates: Vec<Match_Arm_Duplicate> = Vec::new();

	for (Literal, Line) in Collect_Hand_Written_Arms(&Tokens, &Marked) {
		if let Some(Row_Line) = Declared.get(&Literal) {
			Duplicates.push(Match_Arm_Duplicate {
				Literal,

				Line,

				Row_Line: *Row_Line,
			});
		}
	}

	Ok(Duplicates)
}

fn Collect_Tables(Tokens: &[Token_Row]) -> (Vec<(String, usize)>, Vec<bool>) {
	let mut Rows: Vec<(String, usize)> = Vec::new();

	let mut Marked: Vec<bool> = vec![false; Tokens.len()];

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if !(Tokens[Index].Kind == Token_Kind::Ident
			&& matches!(
				Tokens[Index].Text.as_str(),
				"Lookup" | "Trigger" | "Routes" | "Keyed"
			)
			&& Index + 2 < Tokens.len()
			&& Tokens[Index + 1].Kind == Token_Kind::Punct
			&& Tokens[Index + 1].Text == "!"
			&& Tokens[Index + 2].Kind == Token_Kind::Punct
			&& matches!(Tokens[Index + 2].Text.as_str(), "{" | "(" | "["))
		{
			Index += 1;

			continue;
		}

		let Macro_Name = Tokens[Index].Text.clone();

		let Open = Index + 2;

		let Some(Close) = Matching_Close(Tokens, Open) else {
			Index += 1;

			continue;
		};

		let mut Cursor = Open + 1;

		while Cursor + 2 < Close {
			if Tokens[Cursor].Kind == Token_Kind::Ident
				&& Tokens[Cursor].Text == "Rows"
				&& Tokens[Cursor + 1].Kind == Token_Kind::Punct
				&& Tokens[Cursor + 1].Text == ":"
				&& Tokens[Cursor + 2].Kind == Token_Kind::Punct
				&& Tokens[Cursor + 2].Text == "{"
			{
				let Rows_Open = Cursor + 2;

				if let Some(Rows_Close) = Matching_Close(Tokens, Rows_Open) {
					Collect_Rows(
						Tokens,
						&Macro_Name,
						Rows_Open + 1,
						Rows_Close,
						&mut Rows,
						&mut Marked,
					);
				}

				break;
			}

			Cursor += 1;
		}

		Index += 1;
	}

	(Rows, Marked)
}

fn Collect_Rows(
	Tokens: &[Token_Row],

	Macro_Name: &str,

	Start: usize,

	End: usize,

	Rows: &mut Vec<(String, usize)>,

	Marked: &mut [bool],
) {
	let Segments = Split_Top_Level(Tokens, Start, End, ",");

	for (Seg_Start, Seg_End) in Segments {
		if Seg_Start >= Seg_End {
			continue;
		}

		if Macro_Name == "Keyed" {
			for Token in &Tokens[Seg_Start..Seg_End] {
				if Token.Kind == Token_Kind::String {
					Rows.push((Token.Text.clone(), Token.Line));
				}
			}

			continue;
		}

		let Some(Arrow) =
			Find_Top_Level(Tokens, Seg_Start, Seg_End, |Each: &Token_Row| {
				Each.Kind == Token_Kind::Punct && Each.Text == "="
			})
		else {
			continue;
		};

		// The arrow is two tokens `=` `>`.
		if Arrow + 1 >= Seg_End
			|| Tokens[Arrow + 1].Kind != Token_Kind::Punct
			|| Tokens[Arrow + 1].Text != ">"
		{
			continue;
		}

		let Pattern_End =
			Find_Top_Level(Tokens, Seg_Start, Arrow, |Each: &Token_Row| {
				Each.Kind == Token_Kind::Ident && Each.Text == "if"
			})
			.unwrap_or(Arrow);

		for Token in &Tokens[Seg_Start..Pattern_End] {
			if Token.Kind == Token_Kind::String {
				Rows.push((Token.Text.clone(), Token.Line));
			}
		}

		for Slot in Marked.iter_mut().take((Arrow + 2).min(End)).skip(Seg_Start)
		{
			*Slot = true;
		}
	}
}

fn Collect_Hand_Written_Arms(
	Tokens: &[Token_Row],

	Marked: &[bool],
) -> Vec<(String, usize)> {
	let mut Arms: Vec<(String, usize)> = Vec::new();

	for Index in 0..Tokens.len() {
		if Tokens[Index].Kind != Token_Kind::String || Marked[Index] {
			continue;
		}

		if Index == 0 {
			continue;
		}

		let Prev = &Tokens[Index - 1];

		if !(Prev.Kind == Token_Kind::Punct
			&& matches!(Prev.Text.as_str(), "{" | "," | "}"))
		{
			continue;
		}

		let mut Literals: Vec<usize> = vec![Index];

		let mut Cursor = Index + 1;

		while Cursor + 1 < Tokens.len()
			&& Tokens[Cursor].Kind == Token_Kind::Punct
			&& Tokens[Cursor].Text == "|"
			&& Tokens[Cursor + 1].Kind == Token_Kind::String
		{
			Literals.push(Cursor + 1);

			Cursor += 2;
		}

		if !At_Arrow(Tokens, Cursor) {
			continue;
		}

		for Literal in Literals {
			Arms.push((Tokens[Literal].Text.clone(), Tokens[Literal].Line));
		}
	}

	Arms
}

fn At_Arrow(Tokens: &[Token_Row], From: usize) -> bool {
	if From + 1 < Tokens.len()
		&& Tokens[From].Kind == Token_Kind::Punct
		&& Tokens[From].Text == "="
		&& Tokens[From + 1].Kind == Token_Kind::Punct
		&& Tokens[From + 1].Text == ">"
	{
		return true;
	}

	if From < Tokens.len()
		&& Tokens[From].Kind == Token_Kind::Ident
		&& Tokens[From].Text == "if"
	{
		let mut Depth = 0usize;

		let mut Cursor = From + 1;

		while Cursor + 1 < Tokens.len() {
			if Tokens[Cursor].Kind == Token_Kind::Punct {
				match Tokens[Cursor].Text.as_str() {
					"(" | "[" | "{" => Depth += 1,

					")" | "]" | "}" => {
						if Depth == 0 {
							return false;
						}

						Depth -= 1;
					},

					"," if Depth == 0 => return false,

					"=" if Depth == 0
						&& Tokens[Cursor + 1].Kind == Token_Kind::Punct
						&& Tokens[Cursor + 1].Text == ">" =>
					{
						return true;
					},

					_ => {},
				}
			}

			Cursor += 1;
		}
	}

	false
}

fn Find_Top_Level<P: Fn(&Token_Row) -> bool>(
	Tokens: &[Token_Row],

	Start: usize,

	End: usize,

	Predicate: P,
) -> Option<usize> {
	let mut Depth = 0usize;

	let mut Index = Start;

	while Index < End {
		if Tokens[Index].Kind == Token_Kind::Punct {
			match Tokens[Index].Text.as_str() {
				"(" | "[" | "{" => Depth += 1,

				")" | "]" | "}" => Depth = Depth.saturating_sub(1),

				_ => {},
			}
		}

		if Depth == 0 && Predicate(&Tokens[Index]) {
			return Some(Index);
		}

		Index += 1;
	}

	None
}

fn Split_Top_Level(
	Tokens: &[Token_Row],

	Start: usize,

	End: usize,

	Separator: &str,
) -> Vec<(usize, usize)> {
	let mut Parts: Vec<(usize, usize)> = Vec::new();

	let mut Depth = 0usize;

	let mut Part_Start = Start;

	for Index in Start..End {
		if Tokens[Index].Kind == Token_Kind::Punct {
			match Tokens[Index].Text.as_str() {
				"(" | "[" | "{" => Depth += 1,

				")" | "]" | "}" => Depth = Depth.saturating_sub(1),

				_ if Tokens[Index].Text == Separator && Depth == 0 => {
					Parts.push((Part_Start, Index));

					Part_Start = Index + 1;
				},

				_ => {},
			}
		}
	}

	Parts.push((Part_Start, End));

	Parts
}

fn Matching_Close(Tokens: &[Token_Row], Open: usize) -> Option<usize> {
	let mut Stack: Vec<char> = Vec::new();

	let mut Index = Open;

	while Index < Tokens.len() {
		if Tokens[Index].Kind == Token_Kind::Punct {
			match Tokens[Index].Text.as_str() {
				"{" => Stack.push('}'),

				"(" => Stack.push(')'),

				"[" => Stack.push(']'),

				"}" | ")" | "]" => {
					let Expected = Stack.pop()?;

					if Tokens[Index].Text.chars().next() == Some(Expected) {
						if Stack.is_empty() {
							return Some(Index);
						}
					} else {
						return None;
					}
				},

				_ => {},
			}
		}

		Index += 1;
	}

	None
}

const Ignore_Directories: &[&str] = &[
	"Target",
	"Dependency",
	"node_modules",
	"Documentation",
	"dist",
	"build",
	".git",
	".turbo",
	".astro",
	"coverage",
];

use bbtree::unsync::BBTreeMap;
use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To, Walk, Walk_Options},
};

use crate::Validate::Rust_Source::{Token_Kind, Token_Row};
