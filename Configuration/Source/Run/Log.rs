//! # Run::Log: the run's status lines
//!
//! ## Contract
//!
//! - `Complete::Fn`, `Failure::Fn`, `Header::Fn`, `HotReload::Fn`, `Start::Fn`,
//!   `Success::Fn`, `Warning::Fn` and `Watch::Fn` write the run's status lines.
//! - `MUST NOT` rewrite the line text or colours; they are the output contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its line
//!   contract.
//!
//! Schema index: `Log` declares its child modules.

pub mod Complete;

pub mod Failure;

pub mod Header;

pub mod HotReload;

pub mod Start;

pub mod Success;

pub mod Warning;

pub mod Watch;
