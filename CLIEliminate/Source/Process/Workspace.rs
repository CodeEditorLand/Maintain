//! # CLIEliminate::Process::Workspace: the workspace snapshot, path keys and alias rules
//!
//! ## Contract
//!
//! - `Path::Encode(Path:&Path) -> String`: one absolute, slash-normalized module
//!   key shared by workspace modules, selected plans and alias rules.
//! - `Modules::Fn(Root:&Path) -> Result::Type<Vec<ModuleRow>>`: read every
//!   non-declaration script module the CLI walk fence reaches under `Root`
//!   into `Eliminate::Stage::TypeScript::Propagate::Module::ModuleRow` rows.
//! - `Aliases::Fn(Root:&Path) -> Vec<Alias::Rule>`: read the root and
//!   `Element/*` package manifests and `tsconfig*.json` files through the
//!   host text reader and project their export maps and path aliases through
//!   `Eliminate::Stage::TypeScript::Propagate::Alias`.
//!
//! ## Limits
//!
//! - Reads every script module only when a promotion exists; unreadable files
//!   and manifests are skipped, not errors, except `Modules` propagation of the
//!   read failure.
//! - Non-recursive manifest discovery: root and `Element/*` only.
//! - Declaration files (`.d.ts`, `.d.mts`, `.d.cts`) stay out of the module
//!   snapshot.

#[path = "Workspace/Aliases.rs"]
pub(in crate::Process) mod Aliases;

#[path = "Workspace/Modules.rs"]
pub(in crate::Process) mod Modules;

#[path = "Workspace/Path.rs"]
pub(in crate::Process) mod Path;
