//! # GeneratorRegistry::Generator::Mechanism: canonical emission mechanism of a generator row
//!
//! ## Contract
//!
//! - `Enum`: canonical emission mechanism of a generator row.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::Generator`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.

pub mod From_Label;

pub mod Label;

/// One emission mechanism of a generation-ledger row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Rust tokens built by `quote!` and printed by `Hosted::Code::Pretty`.
	Quote,

	/// TypeScript AST built by `Syntactic::TypeScript` and rendered by its
	/// machine.
	Syntactic,

	/// Compile-time macro or proc-macro expansion.
	Macro,

	/// Template text explicitly exempt from AST emission checks.
	TemplateExempt,

	/// Human-readable report or certificate text.
	Report,

	/// Configuration or wire data.
	Config,
}
