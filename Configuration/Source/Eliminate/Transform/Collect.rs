//! # Eliminate::Transform::Collect: the structural filter
//!
//! ## What this is
//!
//! Scan a block's statement list and return every `let` binding that is
//! structurally eligible: a plain identifier pattern, no `mut` or `ref`, an
//! initialiser, no `else` branch, and at least one statement after it.
//!
//! ## Why it exists
//!
//! Structure alone decides whether a binding may be considered; how often it
//! is read is a later question. Keeping the two apart means the count can be
//! wrong for a reason the reader can see.
//!
//! ## What it refuses
//!
//! - A destructured pattern: a tuple or struct pattern has no one name.
//! - A `mut` or `ref` binding: the qualifier would be lost.
//! - A typed binding: the annotation is not carried to the use site, so an
//!   initialiser whose type came from the annotation (`collect`, `into`,
//!   `parse`, `from_str`) would stop compiling there.
//! - A diverging `let ... else`: the pattern is not plain.
//! - An attributed binding: skipped unless `InlineComments` is set.
//! - The last statement: there is nothing after it to inline into.

use syn::{Block, Pat, Stmt};

use super::Candidate;

/// Every structurally eligible `let` binding in the block.
pub fn Fn(Block:&Block, InlineComments:bool) -> Vec<Candidate::Struct> {
	let Length = Block.stmts.len();

	Block
		.stmts
		.iter()
		.enumerate()
		// A candidate needs at least one statement after it.
		.filter(|(Index, _)| *Index + 1 < Length)
		.filter_map(|(Index, Statement)| {
			let Stmt::Local(Local) = Statement else {
				return None;
			};

			// Skip an attributed let unless the caller opted in.
			match !InlineComments && !Local.attrs.is_empty() {
				true => return None,

				false => {},
			}

			// It must have an initialiser.
			let Initializer = M!(Let_Some(&Local.init, Initializer, {
				return None;
			}));

			// A diverging pattern is never inlined.
			match Initializer.diverge.is_some() {
				true => return None,

				false => {},
			}

			// The pattern must be a plain identifier. A typed binding is
			// refused: the annotation is not carried to the use site.
			let Pattern = match &Local.pat {
				Pat::Ident(Identifier) => Identifier,

				_ => return None,
			};

			let Qualified = Pattern.by_ref.is_some()
				|| Pattern.mutability.is_some()
				|| Pattern.subpat.is_some();

			match Qualified {
				true => return None,

				false => {},
			}

			Some(Candidate::Struct {
				Identifier:Pattern.ident.to_string(),

				StmtIndex:Index,

				Initializer:*Initializer.expr.clone(),
			})
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn CollectFrom(Source:&str) -> Vec<Candidate::Struct> {
		let File:syn::File = syn::parse_str(Source).expect("parse");

		// The first function body is the one under test.
		for Item in &File.items {
			match Item {
				syn::Item::Fn(Found) => return Fn(&Found.block, false),

				_ => {},
			}
		}

		vec![]
	}

	#[test]
	fn SimpleLetIsCandidate() {
		let Candidates = CollectFrom("fn f() { let X = 5; f(X); }");

		assert_eq!(Candidates.len(), 1);

		assert_eq!(Candidates[0].Identifier, "X");
	}

	#[test]
	fn MutLetExcluded() {
		let Candidates = CollectFrom("fn f() { let mut X = 5; f(X); }");

		assert!(Candidates.is_empty());
	}

	#[test]
	fn TypedLetExcluded() {
		let Candidates = CollectFrom("fn f() { let X: i32 = 5; g(X); }");

		assert!(Candidates.is_empty());
	}

	#[test]
	fn DestructuringExcluded() {
		let Candidates = CollectFrom("fn f() { let (A, B) = pair; f(A); }");

		assert!(Candidates.is_empty());
	}

	#[test]
	fn NoInitExcluded() {
		let Candidates = CollectFrom("fn f() { let X: i32; X = 5; f(X); }");

		assert!(Candidates.is_empty());
	}

	#[test]
	fn LastStmtExcluded() {
		// X is the last statement: nothing follows to inline into.
		let Candidates = CollectFrom("fn f() { f(1); let X = 5; }");

		assert!(Candidates.is_empty());
	}

	#[test]
	fn LetElseExcluded() {
		let Candidates = CollectFrom(
			r#"fn f() {
                let Ok(X) = foo() else { return; };
                f(X);
            }"#,
		);

		assert!(Candidates.is_empty());
	}

	#[test]
	fn TwoConsecutiveCandidates() {
		let Candidates = CollectFrom(
			r#"fn f() {
                let A = 1;
                let B = A + 1;
                g(B);
            }"#,
		);

		assert_eq!(Candidates.len(), 2);

		assert_eq!(Candidates[0].Identifier, "A");

		assert_eq!(Candidates[1].Identifier, "B");
	}

	#[test]
	fn AttributedLetExcludedByDefault() {
		let Candidates = CollectFrom(
			r#"fn f() {
                #[allow(unused)]
                let X = 5;
                g(X);
            }"#,
		);

		assert!(Candidates.is_empty());
	}

	#[test]
	fn AttributedLetIncludedWhenOptIn() {
		let File:syn::File = syn::parse_str(
			r#"fn f() {
                #[allow(unused)]
                let X = 5;
                g(X);
            }"#,
		)
		.unwrap();

		let Block = match &File.items[0] {
			syn::Item::Fn(Found) => &Found.block,

			_ => panic!(),
		};

		let Candidates = Fn(Block, true);

		assert_eq!(Candidates.len(), 1);
	}
}
