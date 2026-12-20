//! # Format::Blank::Rust: the blank-line rule for Rust source
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> Type<Outcome::Struct>`: apply the
//!   blank-line rule to one Rust file; return `Changed`, `Unchanged` or
//!   `Skipped`.
//! - `Transform(Source:&str) -> String`: the source with a blank line after
//!   every boundary that earns one.
//! - `MUST` leave a line inside a multi-line string, a raw string, a character
//!   literal or a block comment as written (mechanism: `Mid`, `Scan::String`,
//!   `Scan::Block`).
//! - `MUST` skip a path under a `Runtime::Walk::Skip::Directory` directory, a
//!   file that is not UTF-8 and a file the walk cannot read (mechanism: `Keep`,
//!   `std::str::from_utf8`, `match`).
//! - `MUST` write the file only when `Transform` changed the text (mechanism:
//!   `Done == Text`).
//! - `MUST` fence attribute lists, `use` blocks, macro brace bodies, module
//!   openers and comment lines so none of them earns a blank line, and `MUST`
//!   treat a `local` preamble as a statement ending in `;` so the blank after
//!   it separates the header from its shapes (mechanism: `Attribute`, `Use`,
//!   `Macro`, `Module`, `Local`, `Comment`, `Insert`).
//!
//! ## Limits
//!
//! - Scans line by line; a string, raw string or block comment spanning lines
//!   is tracked through `Mid`, but nested block comments are not counted, so
//!   the first `*/` closes the comment.
//! - Does not decide whether the file is generated; `Tree` asks `Generated`
//!   before a target reaches this pass.
//!
//! Implementation detail: `OpenBraceMaxDepth`, `Mid`, `Read`,
//! `Keep`, `Attribute`, `Use`, `Local`, `Macro`, `Module`, `Comment`,
//! `Changed`, `Unchanged` and `Skipped` are the module's own, used only by
//! `Fn` and `Transform`.

use std::{
	fs,
	path::{Component, Path},
};

use crate::{
	Format::{
		Blank::{Insert, Scan, State, Step},
		Outcome,
		Target,
	},
	Runtime::Error::Result::Type,
};

/// The brace depth at which a `{` still earns a blank line.
///
/// One covers `impl`, `enum` and `struct`; the `if`, `for` and `match`
/// bodies inside one are left alone. A `mod` body is fenced separately
/// because `rustfmt` does not re-collapse a blank line there.
const OpenBraceMaxDepth:usize = 1;

/// Apply the blank-line rule to one Rust file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {

	if !Keep(&Target.Path) {
		return Ok(Skipped(Target));
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = M!(Take_Ok_Or(
		std::str::from_utf8(&Bytes),

		Text,

		_,

		return Ok(Skipped(Target))
	));

	let Done = Transform(Text);

	if Done == Text {
		return Ok(Unchanged(Target));
	}

	fs::write(&Target.Path, Done.as_bytes())?;

	Ok(Changed(Target))
}

/// The source with a blank line after every boundary that earns one.
pub fn Transform(Source:&str) -> String {

	let Lines:Vec<&str> = Source.split('\n').collect();

	let mut Out:Vec<&str> = Vec::with_capacity(Lines.len() * 2);

	let mut State = State::default();

	let mut Mid = Mid::default();

	let mut Attribute = false;

	let mut AfterModule = false;

	for (Index, Line) in Lines.iter().enumerate() {
		let (Scanned, Next) = Read(Line, Mid);

		let Inside = Mid.Block || Mid.Raw.is_some() || Mid.Double;

		Mid = Next;

		State.Block = Scanned.Block;

		if !Inside && !State.Block && !Scanned.String {
			Attribute = Attribute::Step(Attribute, Line);

			Use::Step(&mut State, Line);

			Step(&mut State, &Scanned);
		}

		let Blank = Line.trim_end().is_empty()

			&& !Scanned.String
			&& !State.Block
			&& !Inside;

		match Blank {
			true => {
				if !AfterModule {
					Out.push("");
				}
			},

			false => Out.push(Line),
		}

		AfterModule = false;

		let Comment = State.Block || Comment::Line(Line);

		if Inside || Comment || State.InImport || Scanned.String {
			continue;
		}

		if Line.trim_end().is_empty() {
			continue;
		}

		if Module::Open(Line) {
			AfterModule = true;

			continue;
		}

		if Index + 1 >= Lines.len() {
			continue;
		}

		if Attribute {
			continue;
		}

		let Next = Lines[Index + 1];

		if Local::Line(Line) {
			if Insert(&State, Some(';'), Next, OpenBraceMaxDepth) {
				Out.push("");
			}

			continue;
		}

		if Macro::Open(Line) {
			continue;
		}

		if Insert(&State, Scanned.Last, Next, OpenBraceMaxDepth) {
			Out.push("");
		}
	}

	Out.join("\n")
}

/// The string and comment state a line leaves open.
#[derive(Debug, Clone, Copy, Default)]
struct Mid {

	/// Whether the line starts or ends inside a `/* */` comment.
	Block:bool,

	/// The number of `#` in an open raw string, or none.
	Raw:Option<usize>,

	/// Whether the line starts or ends inside a double-quoted string.
	Double:bool,
}

/// Read one Rust line, reporting only the delimiters that are code.
fn Read(Line:&str, Mid:Mid) -> (Scan, Mid) {

	let Chars:Vec<char> = Line.chars().collect();

	let Length = Chars.len();

	let mut Scanned = Scan { Block:Mid.Block, ..Default::default() };

	let mut Position = 0usize;

	let mut InDouble = Mid.Double;

	let mut InChar = false;

	let mut InRaw = Mid.Raw.is_some();

	let mut RawHash = Mid.Raw.unwrap_or(0);

	while Position < Length {
		let Character = Chars[Position];

		if InDouble {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '"' {
				InDouble = false;
			}

			Position += 1;

			continue;
		}

		if InChar {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '\'' {
				InChar = false;
			}

			Position += 1;

			continue;
		}

		if InRaw {
			if Character == '"' {
				let mut Hashes = 0usize;

				let mut Next = Position + 1;

				while Next < Length && Chars[Next] == '#' {
					Hashes += 1;

					Next += 1;
				}

				if Hashes >= RawHash {
					InRaw = false;

					Position = Position + 1 + RawHash;
				} else {
					Position += 1;
				}

				continue;
			}

			Position += 1;

			continue;
		}

		if Scanned.Block {
			if Character == '*'
				&& Position + 1 < Length
				&& Chars[Position + 1] == '/'
			{
				Scanned.Block = false;

				Position += 2;

				continue;
			}

			Position += 1;

			continue;
		}

		if Character == 'r' || Character == 'b' {
			let mut Start = Position;

			if Character == 'b'
				&& Position + 1 < Length
				&& Chars[Position + 1] == 'r'
			{
				Start += 1;
			}

			let mut Next = Start + 1;

			if Next < Length && Chars[Next] == 'r' {
				Next += 1;
			}

			let mut Count = 0usize;

			while Next < Length && Chars[Next] == '#' {
				Count += 1;

				Next += 1;
			}

			if Next < Length && Chars[Next] == '"' {
				InRaw = true;

				RawHash = Count;

				Position = Next + 1;

				continue;
			}
		}

		if Character == '"' {
			InDouble = true;

			Position += 1;

			continue;
		}

		if Character == '\'' {
			let mut Peek = Position + 1;

			if Peek < Length {
				if Chars[Peek] == '\\' {
					Peek += 2;

					if Peek < Length && Chars[Peek] == '\'' {
						InChar = true;

						Position += 1;

						continue;
					}
				} else if Chars[Peek] != '\'' {
					let mut Quote = None;

					let mut At = Peek + 1;

					while At < Length {
						if Chars[At] == '\'' {
							Quote = Some(At);

							break;
						}

						At += 1;
					}

					match Quote {
						Some(At) => {
							if At - Peek <= 2 {
								InChar = true;

								Position += 1;

								continue;
							}
						},

						None => {},
					}
				}
			}

			Scanned.Last = Some(Character);

			Position += 1;

			continue;
		}

		if Character == '/' && Position + 1 < Length {
			match Chars[Position + 1] {
				'/' => break,

				'*' => {
					Scanned.Block = true;

					Position += 2;

					continue;
				},

				_ => {},
			}
		}

		match Character {
			'(' => Scanned.Paren += 1,

			')' => Scanned.Paren -= 1,

			'{' => Scanned.Brace += 1,

			'}' => Scanned.Brace -= 1,

			_ => {},
		}

		if !Character.is_whitespace() {
			Scanned.Last = Some(Character);
		}

		Position += 1;
	}

	Scanned.String = InDouble || InChar || InRaw;

	let Block = Scanned.Block;

	(
		Scanned,

		Mid {
			Block,
			Double:InDouble,
			Raw:if InRaw { Some(RawHash) } else { None },
		},
	)
}

/// Whether the pass may rewrite `At`.
fn Keep(At:&Path) -> bool {

	for Each in At.components() {
		match Each {
			Component::Normal(Name) => {
				if crate::Runtime::Walk::Skip::Directory(
					&Name.to_string_lossy(),
				) {
					return false;
				}
			},

			_ => {},
		}
	}

	true
}

/// The attribute-list fence: an attribute's items are not a macro's.
mod Attribute {
	/// Track whether `Line` is inside an attribute list.
	pub fn Step(Open:bool, Line:&str) -> bool {
		let Trimmed = Line.trim();

		match Open {
			false => {
				match Trimmed.starts_with("#[") || Trimmed.starts_with("#![") {
					true => !Trimmed.contains(']'),

					false => false,
				}
			},

			true => {
				match Trimmed.starts_with(']') {
					true => false,

					false => true,
				}
			},
		}
	}
}

/// The `use` fence: a `use { ... }` block is one statement.
mod Use {
	use crate::Format::Blank::State;

	/// Track whether `Line` is inside a `use` block.
	pub fn Step(State:&mut State, Line:&str) {
		if Open(Line) {
			State.InImport = true;
		}

		if State.InImport {
			State.Import += Count(Line, '{') - Count(Line, '}');

			if State.Import <= 0 {
				State.InImport = false;

				State.Import = 0;
			}
		}
	}

	/// Whether `Line` opens a `use` block.
	fn Open(Line:&str) -> bool {
		let Rest = M!(Take_Some_Or(
			Line.trim_start().strip_prefix("use"),

			Rest,

			return false
		));

		match Rest.chars().next() {
			Some(Character) => Character.is_whitespace(),

			None => false,
		}
	}

	/// How many times `Character` occurs in `Line`.
	fn Count(Line:&str, Character:char) -> i64 {
		Line.matches(Character).count() as i64
	}
}

/// The `local` fence: a lexicon preamble stays attached to its macro opener.
mod Local {
	/// Whether `Line` is a lexicon's `local` declaration.
	pub fn Line(Line:&str) -> bool {
		let Trimmed = Line.trim();

		let Rest = M!(Let_Some(Trimmed.strip_prefix("local"), Rest, {
			return false;
		}));

		if Rest.is_empty() {
			return true;
		}

		if !Rest.starts_with(char::is_whitespace) {
			return false;
		}

		let Name = Rest.trim();

		!Name.is_empty()

			&& Name.chars().all(|Each| Each.is_alphanumeric() || Each == '_')
	}
}

/// The macro fence: a brace body is not a Rust block.
mod Macro {
	/// Whether `Line` opens a macro invocation with a brace body.
	pub fn Open(Line:&str) -> bool {
		let Trimmed = Line.trim_end();

		let Rest = M!(Let_Some(Trimmed.strip_suffix('{'), Rest, {
			return false;
		}));

		Rest.trim_end().ends_with('!')
	}
}

/// The module fence: a module body opens under its own brace, not a blank.
mod Module {
	/// Whether `Line` opens a module body.
	pub fn Open(Line:&str) -> bool {
		let Trimmed = Line.trim();

		let Rest = M!(Let_Some(Trimmed.strip_suffix('{'), Rest, {
			return false;
		}));

		let Rest = Visibility(Rest.trim_end().trim_start());

		let Rest = M!(Let_Some(Rest.strip_prefix("mod"), Rest, {
			return false;
		}));

		match Rest.chars().next() {
			Some(Character) => Character.is_whitespace(),

			None => false,
		}
	}

	/// `Line` without its leading visibility qualifier, or `Line` itself.
	fn Visibility(Line:&str) -> &str {
		let Rest = M!(Let_Some(Line.strip_prefix("pub"), Rest, {
			return Line;
		}));

		match Rest.chars().next() {
			Some('(') => {
				match Rest.find(')') {
					Some(Close) => Rest[Close + 1..].trim_start(),

					None => Line,
				}
			},

			Some(Character) => {
				match Character.is_whitespace() {
					true => Rest.trim_start(),

					false => Line,
				}
			},

			None => Line,
		}
	}
}

/// The comment fence: a comment line is not a statement.
mod Comment {
	/// Whether `Line` is a comment or a comment continuation.
	pub fn Line(Line:&str) -> bool {
		let Trimmed = Line.trim_start();

		Trimmed.starts_with("//")

			|| Trimmed.starts_with("/*")

			|| Trimmed.starts_with('*')
	}
}

/// The record of a file this pass rewrote.
fn Changed(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:true,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:false,
	}
}

/// The record of a file this pass read and left alone.
fn Unchanged(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:false,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:false,
	}
}

/// The record of a file this pass will not rewrite.
fn Skipped(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:false,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:true,
	}
}
