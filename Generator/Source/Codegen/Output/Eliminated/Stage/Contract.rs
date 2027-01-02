//! # Codegen::Output::Eliminated::Stage::Contract: the codegen write stage
//!
//! ## Contract
//!
//! - `StageContract`: the codegen half of the generation effect interpreter's
//!   single write stage: `Write` and `Changed` form and stamp through
//!   `Eliminated::Fn` (`Eliminate::Stage::Emit::Form::Checked::Fn`), which
//!   gates `.ts` through the shared tsrs
//!   `Syntactic::TypeScript::Validate::Gate`; the stage additionally gates
//!   `.mts`/`.cts` through `Table::Validate_At` (OXC parse plus the tsrs
//!   `TypeCheck::Gate`) and `.tsx` through `TypeCheck::Gate` before comparing
//!   or writing, and then either writes through
//!   `Hosted::File::Writes::WriteChanged::Fn` or compares the formed bytes; `Delete`
//!   removes one file.
//! - Before forming, the stage asks `Eliminate::Stage::Emit::Cache::Decide`
//!   under `Eliminated::Variant`; a hit whose recorded raw-input digest and
//!   existing output digest match skips Form, validation and Save and reports
//!   unchanged. A miss records the final output digest through
//!   `Decision::Commit` on a real run only.
//! - `MUST` dispatch on `At`'s extension through the `Eliminate` library, never
//!   on a local extension list (mechanism: `Eliminate::Stage::Source::Fn`).

/// The codegen write stage for `Generation::Effect::Apply`.
pub struct StageContract;
