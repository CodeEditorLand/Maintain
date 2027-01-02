//! # Tools::TauriSurface::Command::Parse::Fallback: regex fallback for `generate_handler![...]` when `syn::parse_file` fails.
//!
//! ## Contract
//!
//! - `Fn`: Regex fallback for `generate_handler![...]` when `syn::parse_file` fails.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Regex fallback for `generate_handler![...]` when `syn::parse_file` fails.
pub(in crate::Tools::TauriSurface) fn Fn(
	Source: &str,
) -> Result<Vec<HandlerEntry>, String> {
	let Some(MarkerIndex) = Source.find("generate_handler![") else {
		return Err("generate_handler![ not found".to_string());
	};

	let Open = Source[MarkerIndex..]
		.find('[')
		.map(|Index| MarkerIndex + Index)
		.ok_or_else(|| "generate_handler![ not found".to_string())?;

	let mut Depth = 0usize;

	let mut Close = None;

	for (Offset, Character) in Source[Open..].char_indices() {
		match Character {
			'[' => Depth += 1,

			']' => {
				Depth -= 1;

				if Depth == 0 {
					Close = Some(Open + Offset);

					break;
				}
			},

			_ => {},
		}
	}

	let Some(Close) = Close else {
		return Err("generate_handler![ is not closed".to_string());
	};

	let Block = &Source[Open + 1..Close];

	let mut Segments = Vec::new();

	let mut Current = String::new();

	let mut Bracket = 0i32;

	let mut Parenthesis = 0i32;

	for Character in Block.chars() {
		match Character {
			'[' => Bracket += 1,

			']' => Bracket -= 1,

			'(' => Parenthesis += 1,

			')' => Parenthesis -= 1,

			_ => {},
		}

		if Character == ',' && Bracket == 0 && Parenthesis == 0 {
			Segments.push(Current.clone());

			Current.clear();
		} else {
			Current.push(Character);
		}
	}

	if !Current.trim().is_empty() {
		Segments.push(Current);
	}

	let Comment = Hosted::Regex::Compile::Fn(r"//[^\n]*")
		.expect("comment regex is valid");

	let CfgRegex = Hosted::Regex::Compile::Fn(
		r#"#\[\s*cfg\s*\(\s*feature\s*=\s*"([^"]+)"\s*\)\s*\]"#,
	)
	.expect("cfg regex is valid");

	let Attribute = Hosted::Regex::Compile::Fn(r"#\[[^\]]*\]")
		.expect("attribute regex is valid");

	let mut Commands = Vec::new();

	for Segment in Segments {
		let mut Text = Comment.replace_all(&Segment, " ").to_string();

		let Cfg = CfgRegex
			.captures_iter(&Text)
			.map(|Each| Each[1].to_string())
			.collect::<Vec<_>>();

		Text = Attribute.replace_all(&Text, " ").trim().to_string();

		if Text.is_empty() {
			continue;
		}

		let Path = Text
			.chars()
			.filter(|Each| !Each.is_whitespace())
			.collect::<String>();

		let Fn_Name = Path.rsplit("::").next().unwrap_or("").to_string();

		if !IsIdentifier(&Fn_Name) {
			return Err(format!(
				"Unrecognised generate_handler! entry: {Text}"
			));
		}

		Commands.push(HandlerEntry { Fn_Name, Path, Cfg });
	}

	Ok(Commands)
}

use crate::Tools::TauriSurface::Command::Parse::Identifier::Fn as IsIdentifier;
use crate::Tools::TauriSurface::Command::Row::HandlerEntry::Struct as HandlerEntry;
