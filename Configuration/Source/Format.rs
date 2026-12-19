//! # Format: the formatting pass and the values it decides
//!
//! ## Contract
//!
//! - `Schema index:` declares the format context: the six passes of
//!   `Kind::Enum`, the walk (`Tree`), the ownership table (`Dispatch`), the
//!   generated-file fence (`Generated`), the native rules (`LineEnding`,
//!   `Markdown`, `Blank`, `Keys`), the four program passes (`Shell`, `Rust`,
//!   `TypeScript`, `Python`), the run (`Run`) and the report (`Show`, `Report`,
//!   `Outcome`, `Target`).
//! - `MUST` route every external program through `Runtime::Command` (mechanism:
//!   `Shell`, `Rust`, `TypeScript` and `Python` call `Command::Run::Fn`).
//! - `MUST` hand each program a batch of paths, never one spawn per file
//!   (mechanism: `Batch` chunks in each program pass).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the passes.
//! - Does not re-implement a formatter whose behaviour is a program's opinion;
//!   `LineEnding`, `Markdown`, `Blank` and `Keys` are the rules written here.

pub mod Blank;

pub mod Dispatch;

pub mod Generated;

pub mod Keys;

pub mod Kind;

pub mod LineEnding;

pub mod Markdown;

pub mod Outcome;

pub mod Python;

pub mod Report;

pub mod Run;

pub mod Rust;

pub mod Shell;

pub mod Show;

pub mod Target;

pub mod Tree;

pub mod TypeScript;
