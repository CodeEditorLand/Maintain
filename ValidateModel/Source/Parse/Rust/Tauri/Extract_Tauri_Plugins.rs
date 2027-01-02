//! # ValidateModel::Parse::Rust::Tauri::Extract_Tauri_Plugins: leaf

/// Collect `tauri_plugin_*` crate references from a Rust source file.
pub fn Fn(
	Source: &str,
) -> Result<BBTreeSet<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("tauri plugin source: {Error}"))?;

	let mut Visitor = Tauri_Plugin_Visitor { Plugins: BBTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	Ok(Visitor.Plugins)
}

use bbtree::unsync::{BBTreeSet};

use crate::Parse::Rust::Tauri::Tauri_Plugin_Visitor::Struct as Tauri_Plugin_Visitor;
