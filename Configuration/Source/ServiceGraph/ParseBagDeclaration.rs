//! # ServiceGraph::ParseBagDeclaration: top-level `CelServicesProbe` keys
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: top-level property keys of `interface
//!   CelServicesProbe` in a `Services.d.ts` text, delegated to the canonical
//!   `Codegen::Generator::Services::Inspect::BagKeys::Writable` reader (the
//!   same OXC extraction the Services codegen and parity gate use). Nested
//!   type-literal members are not included; `readonly` properties and method
//!   signatures are skipped, matching the declaration shape the bag scanner
//!   accepted.
//! - Returns an empty list when the text does not parse or the interface is
//!   absent.
//!
//! ## Limits
//!
//! - Only the first `CelServicesProbe` declaration is read.
//! - `BagKeys::Fn` keeps its historical all-keys behaviour for the Services
//!   manifest/parity gate; `BagKeys::Writable` is the narrower projection used
//!   here.

/// Top-level keys of `interface CelServicesProbe`.
pub fn Fn(Text:&str) -> Vec<String> {
	::CodegenGenerator::Generator::Services::Inspect::BagKeys::Writable(Text)
}
