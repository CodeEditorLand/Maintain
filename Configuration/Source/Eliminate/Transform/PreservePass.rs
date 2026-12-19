//! # Eliminate::Transform::PreservePass: one binding, one byte edit
//!
//! ## What this is
//!
//! Parse the working text, walk every block, find the first eligible binding
//! whose read and declaration can be located by span, and return the text
//! after the two edits - the read replaced by the initialiser's own source
//! and the declaration removed.
//!
//! ## Why it exists
//!
//! One edit per pass is what keeps the byte offsets honest: the text is
//! re-parsed before the next binding is located, so a stale offset cannot
//! corrupt the file. Locating the two ranges by `proc_macro2` spans is what
//! lets the edit work on the author's formatting instead of a canonical
//! rendering of the statement.
//!
//! ## What it refuses
//!
//! - A batched edit: offsets are recomputed by re-parsing.
//! - A top-down visit: inner blocks are processed before the block that
//!   contains them.
//! - A guessed path: a parse failure carries no file name here; the caller
//!   stamps it.
//! - A silent change: `None` means no binding was eligible.
//! - A drifted edit: `Edit::Fn` refuses a range whose bytes differ from the
//!   expected text.

use syn::visit::{self, Visit};

use crate::Eliminate::{Error, Options, Result};
use super::{Edit, Eligible, Find, Span};

/// Inline the first eligible binding in the source, or report none.
pub fn Fn(
	Working:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let AST:syn::File = syn::parse_str(Working).map_err(|Cause| {
		Error::Enum::Parse { Path:String::new(), Source:Cause }
	})?;

	let mut Search = Struct { Options, Working, Found:None };

	Search.visit_file(&AST);

	Ok(Search.Found)
}

/// The visitor that stops at the first block with a usable binding.
struct Struct<'a> {
	Options:&'a Options::Struct,

	Working:&'a str,

	Found:Option<String>,
}

impl<'a, 'ast> Visit<'ast> for Struct<'a> {
	fn visit_block(&mut self, Block:&'ast syn::Block) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		// Bottom-up: an inner binding is inlined before the outer binding
		// whose initialiser contains it, so a read inside the inner block
		// is rewritten while the block is still parsed as Rust.
		visit::visit_block(self, Block);

		match self.Found {
			Some(_) => return,

			None => {},
		}

		let Candidates = Eligible::Fn(Block, self.Options);

		for Each in &Candidates {
			match self.Try(Block, Each) {
				Some(Next) => {
					self.Found = Some(Next);

					return;
				},

				None => {},
			}
		}
	}
}

impl<'a> Struct<'a> {
	/// Build and apply the two edits for one eligible binding, or refuse it.
	fn Try(&self, Block:&syn::Block, Each:&Eligible::Struct) -> Option<String> {
		let UseStmt =
			Block.stmts.get(Each.Candidate.StmtIndex + 1 + Each.Site)?;

		let Found = Find::Fn(
			UseStmt,
			&Each.Candidate.Identifier,
			&Each.Candidate.Initializer,
		)?;

		// An impure initialiser spliced into a borrowing position would have
		// its temporary dropped before the borrow ends.
		match Found.Borrow && !super::Safe::Pure(&Each.Candidate.Initializer) {
			true => return None,

			false => {},
		}

		let (UseStart, UseEnd) = Span::Fn(Found.Span, self.Working)?;

		let (InitStart, InitEnd) =
			Span::Tokens(&Each.Candidate.Initializer, self.Working)?;

		let InitText = self.Working.get(InitStart..InitEnd)?;

		let Replacement = match Found.Literal {
			true => {
				let Literal = self.Working.get(UseStart..UseEnd)?.to_string();

				Literal
					.replace(
						&format!("{{{}}}", Each.Candidate.Identifier),
						&format!("{{{InitText}}}"),
					)
					.replace(
						&format!("{{{}:", Each.Candidate.Identifier),
						&format!("{{{InitText}:"),
					)
			},

			false => {
				match Found.Shorthand {
					true => {
						format!("{}: {}", Each.Candidate.Identifier, InitText)
					},

					false => {
						match Found.Wrap {
							true => format!("({InitText})"),

							false => InitText.to_string(),
						}
					},
				}
			},
		};

		let UseEdit = Edit::Struct {
			Start:UseStart,

			End:UseEnd,

			Expected:self.Working.get(UseStart..UseEnd)?.to_string(),

			Replacement,
		};

		let LetStmt = Block.stmts.get(Each.Candidate.StmtIndex)?;

		let (LetStart, LetEnd) = Span::Tokens(LetStmt, self.Working)?;

		let (DeleteStart, DeleteEnd) =
			Span::Delete(LetStart, LetEnd, self.Working);

		let LetEdit = Edit::Struct {
			Start:DeleteStart,

			End:DeleteEnd,

			Expected:self.Working.get(DeleteStart..DeleteEnd)?.to_string(),

			Replacement:String::new(),
		};

		Edit::Fn(self.Working, &[UseEdit, LetEdit])
	}
}
