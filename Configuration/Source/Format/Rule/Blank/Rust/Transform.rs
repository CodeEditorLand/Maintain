//! # Format::Rule::Blank::Rust::Transform: The source with a blank line after every boundary that earns one.
//!
//! ## Contract
//!
//! - `Fn`: The source with a blank line after every boundary that earns one.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

/// The source with a blank line after every boundary that earns one.
pub fn Fn(Source:&str) -> String {
	let Lines:Vec<&str> = Source.split('\n').collect();

	let mut Out:Vec<&str> = Vec::with_capacity(Lines.len() * 2);

	let mut State = State::Struct::default();

	let mut Mid =
		crate::Format::Rule::Blank::Rust::Support::Scan::Mid::Struct::default();

	let mut Attribute = false;

	let mut AfterModule = false;

	for (Index, Line) in Lines.iter().enumerate() {
		let (Scanned, Next) =
			crate::Format::Rule::Blank::Rust::Support::Scan::Read::Fn(
				Line, Mid,
			);

		let Inside = Mid.Block || Mid.Raw.is_some() || Mid.Double;

		Mid = Next;

		State.Block = Scanned.Block;

		if !Inside && !State.Block && !Scanned.String {
			Attribute = crate::Format::Rule::Blank::Rust::Support::Rule::Attribute::Step::Fn(Attribute, Line);

			crate::Format::Rule::Blank::Rust::Support::Rule::Use::Step::Fn(
				&mut State, Line,
			);

			Step::Fn(&mut State, &Scanned);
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

		if Inside
			|| (State.Block || crate::Format::Rule::Blank::Rust::Support::Scan::Comment::Line::Fn(Line))

			|| State.InImport
			|| Scanned.String
		{
			continue;
		}

		if Line.trim_end().is_empty() {
			continue;
		}

		if crate::Format::Rule::Blank::Rust::Support::Rule::Module::Open::Fn(
			Line,
		) {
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

		if crate::Format::Rule::Blank::Rust::Support::Rule::Local::Line::Fn(
			Line,
		) {
			if Insert::Fn(&State, Some(';'), Next, crate::Format::Rule::Blank::Rust::Support::Scan::OpenBraceMaxDepth::Const) {
				Out.push("");
			}

			continue;
		}

		if crate::Format::Rule::Blank::Rust::Support::Rule::Macro::Open::Fn(
			Line,
		) {
			continue;
		}

		if Insert::Fn(&State, Scanned.Last, Next, crate::Format::Rule::Blank::Rust::Support::Scan::OpenBraceMaxDepth::Const) {
			Out.push("");
		}
	}

	Out.join("\n")
}

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Format::{
		Outcome,
		Rule::Blank::{Insert, Scan, State, Step},
		Target,
	},
};
