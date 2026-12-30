//! # CodegenOutput::Output::Tier: one tier table, the Wind mirror
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier
//!   mirror from the one `Capabilities` table through the TypeScript machine
//!   over the authored `Tier.ts` skeleton, write it through
//!   `Generator::Codegen::Engine::Emit::Write` when its bytes differ and
//!   `DryRun` is false, and return whether it changed.
//! - `MUST` refuse a capability whose default is not one of its values before
//!   rendering (mechanism: `Guard` mapped to `Enum::Manifest`).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//! - Refuses a write or comparison failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not generate a Cocoon mirror; `Mirrors` lists only Wind.
//! - Does not verify the generated TypeScript compiles.
//! - Does not check `Element` in `Render`; the parameter is currently unused.
//!
//! Because: the two mirrors were hand-kept and had drifted (`FileWatcher`
//! defaulted to `Layer4` in Cocoon and `Stub` in Wind); one table means a new
//! tier or changed default is one row.
//!
//! Implementation detail: `Capability`, `Capabilities`, `Mirrors` and `Render`
//! are used by `Fn` alone.
//!
//! Schema index: `Tier` declares its children and owns no definition of its
//! own.

mod Constants;

pub mod CargoFeatures;

pub mod Features;

pub mod Fn;

mod Render;

pub mod Table;
