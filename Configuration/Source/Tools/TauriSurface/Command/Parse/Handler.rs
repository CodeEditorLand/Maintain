//! # Tools::TauriSurface::Command::Parse::Handler: parse the `generate_handler![...]` block into handler entries.
//!
//! ## Contract
//!
//! - `Fn`: Parse the `generate_handler![...]` block into handler entries.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Parse the `generate_handler![...]` block into handler entries.
///
/// Uses the one shared syn parser
/// (`ValidateModel::Parse::Rust::Handler::Extract_Generate_Handler::Fn`) for Rust that parses; the
/// regex fallback below keeps the historical behaviour when `syn::parse_file`
/// refuses a source.
///
/// # Errors
///
/// Returns a message when the macro block is missing, unclosed or holds an
/// entry that is not a Rust function path.
pub fn Fn(Source: &str) -> Result<Vec<HandlerEntry>, String> {
	if let Ok(Some(Shared)) =
		::ValidateModel::Parse::Rust::Handler::Extract_Generate_Handler::Fn(Source)
	{
		return Ok(Shared
			.Entries
			.into_iter()
			.map(|Each| {
				let Cfg = match Each.Cfg.as_deref() {
					Some(Text) => {
						match Text.strip_prefix("feature:") {
							Some(Feature) => vec![Feature.to_string()],

							None => Vec::new(),
						}
					},

					None => Vec::new(),
				};

				HandlerEntry {
					Path: Each.Name.clone(),
					Fn_Name: Each.Name,
					Cfg,
				}
			})
			.collect());
	}

	ParseGenerateHandlerFallback(Source)
}

use crate::Tools::TauriSurface::Command::{
	Parse::Fallback::Fn as ParseGenerateHandlerFallback,
	Row::HandlerEntry::Struct as HandlerEntry,
};
