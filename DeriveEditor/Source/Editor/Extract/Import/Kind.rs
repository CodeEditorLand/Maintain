//! # DeriveEditor::Editor::Extract::Import::Kind: how an imported binding is taken from its target
//!
//! ## Contract
//!
//! - `ImportKindEnum`: one of `Named`, `Default` or `Namespace`, matching the three
//!   import specifier forms TypeScript allows.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// How an imported binding is taken from its target module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportKindEnum {

	/// A named import: `import { Name } from '...'`.
	Named,

	/// A default import: `import Name from '...'`.
	Default,

	/// A namespace import: `import * as Name from '...'`.
	Namespace,
}
