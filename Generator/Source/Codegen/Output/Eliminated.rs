//! # Codegen::Output::Eliminated: inline generated text before it is compared or written
//!
//! ## Contract
//!
//! - `Fn::Fn(At:&Path, Text:&str, Producer:&str) -> Type<String>`: run
//!   `Eliminate::Stage::Emit::Form::Checked::Fn(At, Text, TypeCheck::Counts,
//!   Producer)` and return the inlined, formatted and provenance-stamped text.
//! - `Stage`: the codegen half of the generation effect interpreter's single
//!   write stage: `Write` and `Changed` form and stamp through `Eliminated::Fn`
//!   (`Eliminate::Stage::Emit::Form::Checked::Fn`), which gates `.ts` through
//!   the shared tsrs `Syntactic::TypeScript::Validate::Gate`; the stage
//!   additionally gates `.mts`/`.cts` through `Table::Validate_At` (OXC parse
//!   plus the tsrs `TypeCheck::Gate`) and `.tsx` through `TypeCheck::Gate`
//!   before comparing or writing, and then either writes through
//!   `Hosted::File::Writes::WriteChanged::Fn` or compares the formed bytes; `Delete`
//!   removes one file.
//! - `Variant`: the skip-cache variant tag of this checked stage. Before
//!   forming, the stage asks the shared `Eliminate::Stage::Emit::Cache` under
//!   that variant; a hit (same raw input digest, producer, path, version and
//!   existing output digest) skips Form, validation and Save and reports
//!   unchanged, while a miss runs the stage and records the final digest. A dry
//!   run never records or refreshes a cache record.
//! - `MUST` dispatch on `At`'s extension through the `Eliminate` library, never
//!   on a local extension list (mechanism: `Eliminate::Stage::Source::Fn`).
//! - Refuses a parse failure as `Enum::Manifest` naming `At` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Fn` does not write or compare; `Stage` owns the write and compare
//!   decision for the effect interpreter.
//! - `Stage` does not type-check Rust, JSON, Markdown, JavaScript or JSX; the
//!   TypeScript extensions pass through the tsrs gate and JavaScript keeps the
//!   `Eliminate` error-count guard.
//! - `Fn` validates only through the script error-count guard
//!   (`TypeCheck::Counts`) plus the `.ts` gate inside
//!   `Eliminate::Stage::Emit::Form::Fn`; `Stage` additionally validates
//!   `.mts`/`.cts` through `Table::Validate_At` and `.tsx` through
//!   `TypeCheck::Gate`, so each TypeScript extension passes the gate once.
//!
//! Because: generated text is inlined once before it is diffed and written, so
//! the on-disk bytes and the changed answer agree and no later pass has to
//! detect generated files.
//!
//! Schema index: `Eliminated` declares its children and owns the stage's
//! skip-cache variant tag.

pub mod Fn;

mod Prepare;

pub mod Stage;

mod ValidateScript;

/// Skip-cache variant of the checked codegen write stage: the
/// `TypeCheck::Counts` validator plus the `.mts`/`.cts`/`.tsx` script gate in
/// `ValidateScript`.
pub const Variant: &str = "codegen-eliminated/1\0validator=TypeCheck::Counts\0validate=ValidateScript";
