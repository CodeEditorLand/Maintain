//! # Codegen::Generator::SwallowRules: the Wind SwallowMap rule table from Provider rows
//!
//! ## Contract
//!
//! - `Render::Fn(Providers:&[Store::Inventory::Provider::Type]) -> Result<String,
//!   String>`: patch the authored `SwallowRules.ts` skeleton's `Rules` array
//!   through the TypeScript machine with one typed inline object per
//!   `Store::Inventory::Provider::Swallow_Rules::Fn` row.
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the provider
//!   rows from `Target/Knowledge.redb` when the legacy store exists, otherwise
//!   derive them through `Derive::Provider::Fn` from `Common::Workbench::IPC::Channel::Route::Swallow`,
//!   validate each, render, and write `Target` through
//!   `Codegen::Engine::Emit::Write` only when the text differs and `DryRun` is
//!   false.
//! - `MUST` validate every provider before writing (mechanism: loop over
//!   `Providers` with `?`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unreadable store, an invalid provider or a write failure as
//!   `Enum::Manifest` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Refuses an unreadable existing target through the write stage; a missing
//!   target compares as changed.
//! - Does not check the result of `create_dir_all` on the parent directory.
//! - Does not verify the generated TypeScript compiles.
//!
//! Because: one generator over the store makes the runtime shim's rules a
//! projection of the provider rows instead of a hand-written table.
//!
//! Implementation detail: `Target` is used by `Fn` alone.
//!
//! Schema index: `SwallowRules` declares its children and owns no definition
//! of its own.

mod Constants;

pub mod Fn;

pub mod Render;
