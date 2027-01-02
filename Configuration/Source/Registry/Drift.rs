//! # Registry::Drift: generation-ledger drift checks and structural registry validation
//!
//! ## Contract
//!
//! - `Findings_From::Fn(Rows)`: strict field/section drift check over published
//!   `DerivedGenerationRegistry` rows.
//! - `Findings::Fn(Root)`: reads `Target/Knowledge.redb` and runs
//!   `Findings_From::Fn`; missing/empty rows name the publishing command.
//! - `Validate::Fn()`: structural and cross-table checks (duplicates, empty
//!   columns, policy vs outputs, certificate in outputs, codegen verb links,
//!   operation/enum order, gate resolution, behavior domain id/version).
//!
//! ## Limits
//!
//! - Read-only; it never writes the store or the generated rows. The helper
//!   leaves `Push`, `Compare_Generator` and `Compare_Artifact` stay
//!   crate-private.

pub mod Findings;

pub mod Findings_From;

pub mod Validate;

pub(crate) mod Compare_Artifact;

pub(crate) mod Compare_Generator;

pub(crate) mod Push;
