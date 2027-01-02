//! # Format::Integrity::Tail: refuse a suspicious appended closing-token tail.
//!
//! ## Contract
//!
//! - `Fn(Text) -> Result<(), String>`: inspect the trailing closing-delimiter-only
//!   lines at the end of a source and refuse a suspicious appended tail: two or
//!   more unindented (column zero) trailing closing-only lines. Indented
//!   closing-only lines end healthy multi-line literals, arrays and tables, so a
//!   run of closing-only lines is suspicious only through its unindented lines.
//! - Calibration: the unindented threshold was checked statically over 28,216
//!   healthy scanned first-party source files; the earlier four-line threshold
//!   flagged 163 healthy files whose trailing closers were indented (all had one
//!   unindented line), while two or more unindented trailing closing-only lines
//!   flagged zero healthy files.
//! - A closing-only line carries only `}`, `)`, `]`, `;`, `,` and whitespace and
//!   at least one closing delimiter; trailing blank lines are skipped and the run
//!   stops at the first other line or an interior blank line.
//! - `MUST` report instead of repairing; no closing token is ever appended.
//!
//! ## Limits
//!
//! - Bounded trailing-line heuristic: a truncated file whose bad rebalancing
//!   closed constructs in a conventionally indented way is not proven by the
//!   tail alone; parser errors catch the unclosed cases.
//! - One leaf of `Format::Integrity`; the parent module owns the shared
//!   contract.

/// Refuse a suspicious appended closing-token tail.
///
/// # Errors
///
/// Returns a message naming the trailing closing-only line count and how many
/// are unindented when the tail is suspicious.
pub fn Fn(Text: &str) -> Result<(), String> {
	const Min_Unindented: usize = 2;

	let mut Lines: usize = 0;

	let mut Unindented: usize = 0;

	let mut Closers: usize = 0;

	for Line in Text.lines().rev() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			match Lines {
				0 => continue,

				_ => break,
			}
		}

		let mut Count: usize = 0;

		let mut Only = true;

		for Character in Trimmed.chars() {
			match Character {
				'}' | ')' | ']' => Count += 1,

				';' | ',' => {},

				_ => {
					Only = false;

					break;
				},
			}
		}

		if !Only || Count == 0 {
			break;
		}

		Lines += 1;

		Closers += Count;

		if Line.len() == Trimmed.len() {
			Unindented += 1;
		}
	}

	if Unindented >= Min_Unindented {
		return Err(format!(
			"suspicious appended closing-token tail: {Lines} trailing closing-only line(s) carrying {Closers} closing token(s), {Unindented} unindented; the source may have been truncated and rebalanced instead of repaired"
		));
	}

	Ok(())
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RejectsUnindentedAppendedClosingTailAndAcceptsNormalEnd() {
		assert!(
			Fn("pub fn F() -> i32 {\n\t1\n}\n}\n").is_err(),
			"two unindented trailing closing lines are suspicious"
		);

		assert!(
			Fn("pub fn F() -> i32 {\n\t1\n}\n").is_ok(),
			"one closing line is the normal file end"
		);

		assert!(
			Fn("impl X {\n\tfn A() {\n\t}\n}\n").is_ok(),
			"a conventionally indented nested close is not suspicious"
		);

		assert!(
			Fn("let A = 1;\n}\n}\n}\n}\n").is_err(),
			"four unindented closing-only trailing lines are suspicious"
		);

		assert!(
			Fn(
				"const X = {\n\ta: {\n\t\tb: {\n\t\t\tc: [\n\t\t\t\t1,\n\t\t\t],\n\t\t},\n\t},\n};\n"
			)
			.is_ok(),
			"indented closers of a nested literal are not suspicious"
		);
	}
}
