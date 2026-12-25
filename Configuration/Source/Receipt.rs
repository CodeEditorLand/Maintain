//! # Receipt: what was actually observed
//!
//! ## Contract
//!
//! - `Schema::Const`: the schema identifier `Land.Receipt/0`.
//! - `Write::Fn(Path, Subject, Variant, Tree, Verdict) -> Result<Type::Struct,
//!   Fault::Enum>`: observes every file under `Tree` via
//!   `Verify::Replay::Collect::Fn`, hashes it, sorts by `ID`, and writes the
//!   receipt.
//! - `Observe::Fn(Path, Subject, Variant, Tree, Facts) -> Result<Type::Struct,
//!   Fault::Enum>`: records each service ID from `Facts` with the digest of its
//!   module, or `"absent"`, sorted by `ID`, with verdict `"observed"`.
//! - `Show::Fn(Path) -> Result<Type::Struct, Fault::Enum>`: reads a receipt and
//!   checks its schema.
//! - `MUST` keep the persisted key spelling `Id` for `Observed::ID` (mechanism:
//!   `#[serde(rename = "Id")]`).
//! - Refuses a receipt whose schema differs from `Schema::Const` (mechanism:
//!   `Fault::Enum::Schema` in `Show::Fn`).
//!
//! ## Limits
//!
//! - Does not decide the verdict for `Write::Fn`; the caller passes it
//!   (`Observe::Fn` records `"observed"`).
//! - Does not validate `Subject`, `Variant` or `Verdict` content.
//! - Does not walk with a different population than
//!   `Verify::Replay::Collect::Fn`.
//!
//! Because: a receipt and a verification must compare the same population of
//! files, or a difference could be an artefact of the walk.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fault;

pub mod Observe;

pub mod Observed;

pub mod Persist;

pub mod Schema;

pub mod Show;

pub mod Type;

pub mod Write;
