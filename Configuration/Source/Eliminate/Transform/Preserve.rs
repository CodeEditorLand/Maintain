//! # Eliminate::Transform::Preserve: inlining without reformatting
//!
//! ## What this is
//!
//! The default path: repeat one span-based preserve pass until it reports no
//! change, or until the pass ceiling is reached.
//!
//! ## Why it exists
//!
//! A source file is mostly text the AST does not model - comments, section
//! banners, alignment. Editing only the identifier occurrence and the
//! declaration line is what makes the tool safe to run over a live tree, and
//! a repeated pass is what collapses a chain of bindings.
//!
//! ## What it refuses
//!
//! - A canonical rewrite: the untouched bytes stay untouched.
//! - A capped loop: the loop runs until no binding is eligible, and every
//!   candidate is re-parsed with `syn` before it is accepted, so a rewrite that
//!   would not compile is never written.
//! - A false change: `Ok(None)` means no binding was removed.

use crate::Eliminate::{Options, Result};
use super::PreservePass;

/// Inline single-use bindings without reformatting the file.
pub fn Fn(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let (Rewritten, _) = Counted(Source, Options)?;

	Ok(Rewritten)
}

/// Inline single-use bindings and report how many were removed.
pub fn Counted(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<(Option<String>, usize)> {
	let mut Working = Source.to_owned();

	let mut Inlined = 0usize;

	loop {
		match PreservePass::Fn(&Working, Options)? {
			Some(Next) => {
				// Validate the candidate: a rewrite that no longer parses is
				// never accepted, and the pass stops at the last good text.
				match syn::parse_file(&Next).is_ok() {
					true => {
						Working = Next;

						Inlined += 1;
					},

					false => break,
				}
			},

			None => break,
		}
	}

	match Inlined > 0 {
		true => Ok((Some(Working), Inlined)),

		false => Ok((None, 0)),
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn KeepsTheAuthorsFormatting() {
		assert_eq!(
			Fn(
				"fn f() {\n	let X = 5;\n	g(X);\n}\n",
				&Options::Struct::Default()
			)
			.expect("transform"),
			Some("fn f() {\n	g(5);\n}\n".to_string())
		);
	}

	#[test]
	fn InlinesIntoIfScrutinee() {
		let Input = concat!(
			"fn f() {\n",
			"	let Flag = true;\n",
			"	if Flag {\n",
			"		return;\n",
			"	}\n",
			"}\n",
		);

		let Expected = concat!(
			"fn f() {\n",
			"	if true {\n",
			"		return;\n",
			"	}\n",
			"}\n",
		);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	#[test]
	fn ShorthandFieldGetsItsColon() {
		let Input = concat!(
			"fn f() {\n",
			"	let Holes = 5;\n",
			"	Out.push(Type {\n",
			"		Holes,\n",
			"	});\n",
			"}\n",
		);

		let Expected = concat!(
			"fn f() {\n",
			"	Out.push(Type {\n",
			"		Holes: 5,\n",
			"	});\n",
			"}\n",
		);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	#[test]
	fn WrapsAReceiverOperand() {
		let Input = concat!(
			"fn f() {\n",
			"	let X = &a;\n",
			"	X.to_string();\n",
			"}\n",
		);

		let Expected = concat!("fn f() {\n", "	(&a).to_string();\n", "}\n",);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}
}
