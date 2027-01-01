//! # Generator::Projection: the shared Maintain Container-row text projection emitter
//!
//! Shared by DeriveTransport and every Maintain Container-row generator
//! (task-181; canonical owners folded in task-140).
//!
//! ## Contract
//!
//! - Rust_String: delegates to the canonical Rust literal owner
//!   `Hosted::Code::Literal::Fn` (quoted + escaped through
//!   `Hosted::Escape::Rust`); no local Rust escaper.
//! - TS_String: delegates to the canonical TypeScript literal owner
//!   `Syntactic::TypeScript::Emit::String::Fn` (OXC print_string); no local
//!   TypeScript escaper.
//! - TS_Container_Import: the existing path alias for the canonical
//!   `Common::Generated::TS_Container_Import` owner (no duplicate header).
//! - Pool: the canonical `Hosted::Code::Pool::Pool` owner alias; it interns the
//!   shared `STRINGS` pool, packs `u16` columns and renders the compatibility
//!   pool/column text through `Hosted::Code::Pretty` over the canonical quote!
//!   tokens.
//!
//! ## Limits
//!
//! - Compatibility path only; new generators use `Hosted::Code::Pool`/`Table`
//!   and `Syntactic::TypeScript::Emit::Module`/`Section` directly.
//! - Rendering helpers only; row derivation and validation stay with each
//!   projection owner.

/// Shared Rust string literal escaping for generated projections.
pub fn Rust_String(Text: &str) -> String { Hosted::Code::Literal::Fn(Text) }

/// Shared TypeScript string literal escaping for generated projections.
pub fn TS_String(Text: &str) -> String {
	Syntactic::TypeScript::Emit::String::Fn(Text)
}

/// Canonical TypeScript Container-owner import header for generated
/// projections (existing path alias; owner:
/// `Common::Generated::TS_Container_Import`).
pub use Common::Generated::TS_Container_Import;

/// One const string pool and packed u16 index columns for Container-row
/// projections; canonical owner: `Hosted::Code::Pool::Pool`.
pub type Pool = Hosted::Code::Pool::Pool;

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Delegates_To_Canonical_Escapers_And_Pool_Owner() {
		assert_eq!(Rust_String("a\"b"), "\"a\\\"b\"");

		assert_eq!(TS_String("a\"b"), "\"a\\\"b\"");

		let mut Pool = Pool::New();

		assert_eq!(Pool.Intern(""), 0);

		assert_eq!(Pool.Intern("Value"), 1);

		assert!(Pool.Render_Const_Pool().contains("const STRINGS"));

		assert!(
			Pool::Render_Const_Column("value", &[1]).contains("const VALUE")
		);
	}
}
