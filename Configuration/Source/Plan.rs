//! # Plan: the frozen result of a resolution
//!
//! ## Contract
//!
//! - `Type::Struct`: an immutable plan: `Schema`, `Variant`, `Inputs` and
//!   `Selection`.
//! - `Write::Fn(Path, Variant, Inputs, Selection) -> Result<Type::Struct,
//!   Fault::Enum>`: sort inputs and selection by `ID`, dedup selection by `ID`,
//!   write pretty JSON plus a trailing newline, and return the plan.
//! - `Check::Fn(Path) -> Result<Type::Struct, Fault::Enum>`: read a plan and
//!   refuse a schema other than `Schema::Const`.
//! - `MUST` write `Schema::Const` and check it on read; a reader refuses an
//!   unknown shape (mechanism: `Fault::Enum::Schema`).
//! - `MUST` name each selection subject once: `Write::Fn` sorts and deduplicates
//!   by `ID`.
//! - Refuses a read, parse or write failure as `Fault::Enum::Read` /
//!   `Fault::Enum::Write` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not merge two plans or diff revisions; callers compare plans.
//! - Does not validate that `Variant` is non-empty or that `Inputs` contains
//!   distinct IDs.
//!
//! Because: a plan cannot go stale if it is never edited; a new revision is a
//! new file.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Check;

pub mod Fault;

pub mod Input;

pub mod Schema;

pub mod Selection;

pub mod Type;

pub mod Write;
