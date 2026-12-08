//! # Derive::Command: one upstream module into its registration facts
//!
//! ## What this is
//!
//! The extraction context for command and menu registrations: the registrar
//! call, the command identity it installs, and the menu contribution that
//! references a command without being one.
//!
//! ## Why it exists
//!
//! Wind's catalogue takes the first string literal in the argument list, so a
//! menu registration whose `group` precedes `command.id` yields the group name
//! as a command. Reading the object structurally makes that mistake impossible:
//! the group and the command id are different properties, and a contribution is
//! not a registration.
//!
//! ## What it refuses
//!
//! - A first-literal heuristic: the command id is read from `command.id`, never
//!   from whichever string appears first.
//! - A menu reference as a command: the two are separate records.
//! - An unresolved call: a registrar this vocabulary does not classify is
//!   listed as unresolved, never guessed.
//!
//! Schema index: `Command` declares the extraction and its records.

pub mod Extract;

pub mod Project;
