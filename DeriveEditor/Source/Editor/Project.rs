//! # DeriveEditor::Editor::Project: the behavioural IR a consumer reads
//!
//! ## Contract
//!
//! - `Schema`: the wire schema string `"Land.BehaviouralIR/0"` these records
//!   are written against.
//! - `Projection` and its nested records form one owned, serializable
//!   representation of a selected source module: source identity, selected
//!   types, fields, operations, lowered bodies or `Unsupported` reasons, and
//!   diagnostics.
//! - `MUST` own every field: no `&str` borrowed from the source text or OXC
//!   arena appears here (mechanism: `String`/`Vec` fields).
//! - `MUST NOT` omit a member silently: a refused member keeps its place with
//!   `Unsupported` set (mechanism: `Operation::Unsupported`).
//! - `MUST` record a TypeScript `number` decision and any interface collapse in
//!   `Diagnostic::Note` (mechanism: `Extract`'s notes).
//!
//! ## Limits
//!
//! - Does not provide the consumer's reading types: consumers declare their own
//!   and rely on the wire format's bytes.
//! - Does not resolve types: fields and parameters carry the names `Extract`
//!   declared.
//! - Does not include a separate kind discriminator between a class and an
//!   enum: `Field` versus `Variant` is the discriminator.
//!
//! Because: the consumer's build-time closure must stay free of this
//! OXC-dependent crate, so the wire format's contract is its bytes.
//!
//! Cohesive mechanism: `Projection` and its nested records (`SourceIdentity`,
//! `Module`, `Type`, `Field`, `Parameter`, `Operation`, `Instruction`,
//! `Expression` and the enums) form one serialized schema; splitting them
//! would scatter the wire shape.

#[path = "Project/Contract.rs"]
pub mod Contract;

#[path = "Project/Expression.rs"]
pub mod Expression;

#[path = "Project/Model.rs"]
pub mod Model;
