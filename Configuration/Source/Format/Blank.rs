//! # Format::Blank: the blank line a statement boundary earns
//!
//! ## What this is
//!
//! The line rule both source languages share: after a statement or a block
//! opening, a blank line separates it from what follows, and the program
//! that owns the language then normalises the result.
//!
//! ## Why it exists
//!
//! `rustfmt` and Prettier decide a line's shape, not its breathing room:
//! neither inserts a blank line between two statements, and the tree's
//! style wants one. The rule is the same for both languages because it is a
//! rule about boundaries, not about syntax: a `;`, a `}` or a top-level `{`
//! ends a thought, and the next line starts a new one.
//!
//! The pass runs first, on purpose. A blank line inserted after a boundary
//! is one the program then folds into its own layout - `rustfmt` caps a run
//! at one blank line - so the program decides the final shape and this pass
//! only supplies the boundary. Running it afterwards would fight the
//! program's own output.
//!
//! ## What it refuses
//!
//! - A second blank line: an existing blank line is never doubled.
//! - A closing delimiter or a chain: a line that starts with `}`, `)`, `]`,
//!   `,`, `;` or `.` continues the previous thought, so no blank precedes it.
//! - A string, a character, a raw string or a block comment: each dialect scans
//!   its own literals, so a delimiter inside one never moves a depth.
//! - A macro call's arguments, an attribute list, a `use`/`import` block or an
//!   open parenthesis: those are one thought, so a comma inside them is not a
//!   boundary.
//!
//! Implementation detail: `State`, `Scan`, `Step`, `Insert`, `Closing` and
//! `Chain` are the rule's own, used by both dialects.

use std::cmp::max;

pub mod Rust;

pub mod TypeScript;

/// The depth a line leaves behind for the next one.
#[derive(Debug, Clone, Default)]
pub struct State {
	/// Whether the previous line ended inside a `/* */` comment.
	pub Block:bool,

	/// How many parentheses are open.
	pub Paren:i64,

	/// How many braces are open.
	pub Brace:i64,

	/// How many braces the open `use`/`import` block has.
	pub Import:i64,

	/// Whether a `use`/`import` block is open.
	pub InImport:bool,

	/// The brace depth at each open parenthesis, oldest first.
	pub Stack:Vec<i64>,
}

/// What one line did to the depths.
#[derive(Debug, Clone, Default)]
pub struct Scan {
	/// How many parentheses the line opened, less how many it closed.
	pub Paren:i64,

	/// How many braces the line opened, less how many it closed.
	pub Brace:i64,

	/// The last code character on the line, or none for a blank line.
	pub Last:Option<char>,

	/// Whether the line ends inside a `/* */` comment.
	pub Block:bool,

	/// Whether the line ends inside a string, a character or a raw string.
	pub String:bool,
}

/// Apply one line's deltas to the depth state.
///
/// The stack records the brace depth at each open parenthesis, so a comma
/// or a closer can ask how deep the enclosing call is. The push happens
/// before the line's own brace delta is applied, which is what makes the
/// relative depth of a `{` opened by the same line zero.
pub fn Step(State:&mut State, Scan:&Scan) {
	let Close = max(0, -Scan.Paren);

	for _ in 0..Close {
		State.Stack.pop();
	}

	let Open = max(0, Scan.Paren);

	for _ in 0..Open {
		State.Stack.push(State.Brace);
	}

	State.Paren = max(0, State.Paren + Scan.Paren);

	State.Brace = max(0, State.Brace + Scan.Brace);
}

/// Whether a blank line follows a line that ended with `Last`.
pub fn Insert(
	State:&State,

	Last:Option<char>,

	Next:&str,

	OpenBraceMaxDepth:usize,
) -> bool {
	let Last = match Last {
		Some(Last) => Last,

		None => return false,
	};

	if Next.trim().is_empty() {
		return false;
	}

	if Closing(Next) || Chain(Next) {
		return false;
	}

	match Last {
		';' | '}' | ')' => {
			if State.Paren == 0 {
				return true;
			}

			match State.Stack.last() {
				Some(Open) => return State.Brace - Open > 0,

				None => return false,
			}
		},

		',' => {
			if State.Paren == 0 {
				return true;
			}

			match State.Stack.last() {
				Some(Open) => return State.Brace - Open == 0,

				None => return false,
			}
		},

		'{' => {
			if State.Paren == 0 {
				return State.Brace <= OpenBraceMaxDepth as i64;
			}
		},

		_ => {},
	}

	false
}

/// Whether `Line` begins with a delimiter that continues the previous line.
pub fn Closing(Line:&str) -> bool {
	match Line.trim_start().chars().next() {
		Some('}') | Some(')') | Some(']') | Some(',') | Some(';') => true,

		_ => false,
	}
}

/// Whether `Line` begins with a chain call.
pub fn Chain(Line:&str) -> bool { Line.trim_start().starts_with('.') }
