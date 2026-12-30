//! # CodegenDirectoryFence::DirectoryFence: project the per-owner directory fences from Runtime::Walk::Skip
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the shared
//!   `Runtime::Walk::Skip::{Build,Dependency,Generated,Cache}::Const` name
//!   lists, render the three per-owner fence files, write each through
//!   `Generator::CodegenEngine::Engine::Emit::Write` only when its bytes differ and `DryRun` is
//!   false, and return whether any changed.
//! - `MUST` derive every emitted name from the shared lists, never from a
//!   second table (mechanism: `Render::Fn` reads the four shared `Const`s).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a render or write failure as `Enum::Manifest` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Emits projections only; the shared `Runtime::Walk::Skip` leaves remain the
//!   single owner of the names.
//! - Does not add per-owner extras: a justified generic name belongs in the
//!   shared category list.
//!
//! Because: four hand-maintained Skip lists drifted from the shared fence;
//! projecting them from the one owner removes the duplicate tables.
//!
//! Schema index: `DirectoryFence` declares its children and owns no definition
//! of its own.

mod Constants;

pub mod Fn;

mod Render;

mod Target;
