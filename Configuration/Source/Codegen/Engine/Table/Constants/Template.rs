//! # Codegen::Engine::Table::Constants::Template: the compiled `Table.ts` template
//!
//! ## Contract
//!
//! - `Const`: compiled `Table.ts` template (Rest, build time).

/// Compiled `Table.ts` template (Rest, build time).
pub const Const:&str =
	Compile::Template!("Configuration/Source/Codegen/Table.ts");
