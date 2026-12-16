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
//! - An unbounded loop: the pass ceiling is `Fallback::Const`.
//! - A false change: `Ok(None)` means no binding was removed.

use crate::Eliminate::{Fallback::Const as MaxIterations, Options, Result};

use super::PreservePass;

/// Inline single-use bindings without reformatting the file.
pub fn Fn(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let mut Working = Source.to_owned();

	let mut AnyChanged = false;

	for _ in 0..MaxIterations {
		match PreservePass::Fn(&Working, Options)? {
			Some(Next) => {
				Working = Next;

				AnyChanged = true;
			},

			None => break,
		}
	}

	match AnyChanged {
		true => Ok(Some(Working)),

		false => Ok(None),
	}
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn KeepsTheAuthorsFormatting() {
		let Input = "fn f() {\n	let X = 5;\n	println!(\"{}\", X);\n}\n";

		let Expected = "fn f() {\n	println!(\"{}\", 5);\n}\n";

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	#[test]
	fn InlinesIntoAMatchScrutinee() {
		let Input = concat!(
			"fn f() {\n",
			"	let TextValue = T!(Parameter |> Key(\"value\") |> Texted);\n",
			"\n",
			"	let CoalesceEnqueued = match TextValue {\n",
			"		Some(Text) => {\n",
			"			Call(Text.to_string())\n",
			"		},\n",
			"\n",
			"		None => false,\n",
			"	};\n",
			"\n",
			"	if CoalesceEnqueued {\n",
			"		return;\n",
			"	}\n",
			"}\n",
		);

		let Expected = concat!(
			"fn f() {\n",
			"\n",
			"\n",
			"	if match T!(Parameter |> Key(\"value\") |> Texted) {\n",
			"		Some(Text) => {\n",
			"			Call(Text.to_string())\n",
			"		},\n",
			"\n",
			"		None => false,\n",
			"	} {\n",
			"		return;\n",
			"	}\n",
			"}\n",
		);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}
}
