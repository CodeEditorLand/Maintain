//! # DeriveEditor::Editor::Extract::Import: the import reader and its records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Binding`, `Bindings`, `Export`, `Exports`,
//!   `Has`, `Import`, `Imports`, `Kind`, `Probe`, `Read`, `ReadBindings`,
//!   `ReadExports`, `Reexport` and `Usage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Import/Binding.rs"]
pub mod Binding;

#[path = "Import/Bindings.rs"]
pub mod Bindings;

#[path = "Import/Export.rs"]
pub mod Export;

#[path = "Import/Exports.rs"]
pub mod Exports;

#[path = "Import/Has.rs"]
pub mod Has;

#[path = "Import/Import.rs"]
pub mod Import;

#[path = "Import/Imports.rs"]
pub mod Imports;

#[path = "Import/Kind.rs"]
pub mod Kind;

#[path = "Import/Probe.rs"]
pub mod Probe;

#[path = "Import/Read.rs"]
pub mod Read;

#[path = "Import/ReadBindings.rs"]
pub mod ReadBindings;

#[path = "Import/ReadExports.rs"]
pub mod ReadExports;

#[path = "Import/Reexport.rs"]
pub mod Reexport;

#[path = "Import/Usage.rs"]
pub mod Usage;

#[cfg(test)]
mod Tests {
	include!("Import/Tests.rs");
}
