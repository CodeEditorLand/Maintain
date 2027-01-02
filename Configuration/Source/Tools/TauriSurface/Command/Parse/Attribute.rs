//! # Tools::TauriSurface::Command::Parse::Attribute: whether an attribute is `#[command]` or `#[tauri::command(...)]`.
//!
//! ## Contract
//!
//! - `Fn`: Whether an attribute is `#[command]` or `#[tauri::command(...)]`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Whether an attribute is `#[command]` or `#[tauri::command(...)]`.
pub(in crate::Tools::TauriSurface) fn Fn(Attr: &syn::Attribute) -> bool {
	let Segments = &Attr.path().segments;

	match Segments.len() {
		1 => Segments[0].ident == "command",

		2 => Segments[0].ident == "tauri" && Segments[1].ident == "command",

		_ => false,
	}
}
