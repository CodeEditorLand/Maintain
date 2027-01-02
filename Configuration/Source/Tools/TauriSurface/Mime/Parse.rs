//! # Tools::TauriSurface::Mime::Parse: parse the static extension -> media-type table from `Hosted::MIME`.
//!
//! ## Contract
//!
//! - `Fn`: Parse the static extension -> media-type table from `Hosted::MIME`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Parse the static extension -> media-type table from `Hosted::MIME`.
///
/// # Errors
///
/// Returns a message when the `ROWS` declaration cannot be located or parsed.
pub fn Fn(Source: &str) -> Result<Vec<MIMERow>, String> {
	if let Ok(File) = syn::parse_file(Source) {
		for Item in File.items {
			if let syn::Item::Const(Constant) = Item {
				if Constant.ident == "ROWS" {
					let mut Rows = Vec::new();

					if ExtractMIMEExpr(&Constant.expr, &mut Rows) {
						return Ok(Rows);
					}
				}
			}
		}
	}

	let Declaration = Hosted::Regex::Compile::Fn(
		r"(?s)ROWS\s*:\s*&\[\s*\(\s*&str\s*,\s*&str\s*\)\s*\]\s*=\s*&\[(.*?)\];",
	)
	.expect("MIME declaration regex is valid");

	let Some(Capture) = Declaration.captures(Source) else {
		return Err("Hosted::MIME::FromExtension::ROWS not found".to_string());
	};

	let Pair =
		Hosted::Regex::Compile::Fn(r#"\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\)"#)
			.expect("MIME pair regex is valid");

	Ok(Pair
		.captures_iter(&Capture[1])
		.map(|Each| {
			MIMERow {
				Extension: Each[1].to_string(),

				MediaType: Each[2].to_string(),
			}
		})
		.collect())
}

use crate::Tools::TauriSurface::Mime::Extract::Fn as ExtractMIMEExpr;
use crate::Tools::TauriSurface::Mime::MIMERow::Struct as MIMERow;
