//! # CodegenServices::Services::Record::Manifest: the authored Services manifest
//!
//! ## Contract
//!
//! - `Model::Struct`: the authored Services manifest row set: the header, the
//!   `__CEL_SERVICES__` declaration, and one `Row` per `Services.d.ts`
//!   interface, bag key or derived shape.
//! - `Fn::Fn() -> Model::Struct`: the ONE authored manifest table, held as
//!   typed Rust rows in the `Row` leaves; `Run`, the parity gate,
//!   `StateAuthority` and the tests read these rows directly, so no JSON copy
//!   exists to parse or drift.
//! - `Validate::Fn` validates the manifest header (`Schema` is required);
//!   `Check::Validate::Fn` resolves every fact reference in these rows against
//!   the Rest `services` and `schemas` facts and refuses any drift.
//! - `Model::Kind`, `Model::Type` and `Model::As_Container` wrap one manifest
//!   as the canonical `CodegenServicesRecordManifest` Container row
//!   (`CodegenServicesRecordManifest:<Schema>`).
//!
//! ## Limits
//!
//! - The manifest is authored source, not a derivation: only its fact
//!   references are checked against the fact tree; the TypeScript member text
//!   and derived shapes stay authored here.
//!
//! Schema index: this file declares its children and owns no definition of its
//! own.

pub mod Fn;

pub mod Model;

pub mod Row;

pub mod Validate;
