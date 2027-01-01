//! # DeriveReverse::Reverse::Extract::JSON: Locate one named top-level `export const <Name>` JSON array/object body.
//!
//! ## Contract
//!
//! - `Fn`: Locate one named top-level `export const <Name>` JSON array/object
//!   body.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract`; the parent module owns the
//!   shared contract.

/// Locate one named top-level `export const <Name>` JSON array/object body.
pub fn Fn<'a>(Text: &'a str, Name: &str) -> Option<&'a str> {
	let Marker = format!("export const {Name}");

	let Start = Text.find(Marker.as_str())?;

	let After = &Text[Start + Marker.len()..];

	let Equal = After.find(" = ")?;

	let Rest = &After[Equal + 3..];

	let Begin = Rest.find(|Each: char| !Each.is_whitespace())?;

	let Open = Rest[Begin..].chars().next()?;

	if Open != '[' && Open != '{' {
		return None;
	}

	let mut Depth: i32 = 0;

	let mut InString = false;

	let mut Escape = false;

	for (Index, Char) in Rest.char_indices() {
		if Index < Begin {
			continue;
		}

		if InString {
			if Escape {
				Escape = false;

				continue;
			}

			match Char {
				'\\' => Escape = true,

				'"' => InString = false,

				_ => {},
			}

			continue;
		}

		match Char {
			'"' => InString = true,

			'[' | '{' => Depth += 1,

			']' | '}' => {
				Depth -= 1;

				if Depth == 0 {
					return Some(&Rest[Begin..Index + Char.len_utf8()]);
				}
			},

			_ => {},
		}
	}

	None
}
