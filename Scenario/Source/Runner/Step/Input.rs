//! # Scenario::Runner::Step::Input: read and parse step arguments
//!
//! ## Contract
//!
//! - `Argument::Fn`: reads a step argument, then a context override.
//! - `Argument_Or::Fn`: reads a step argument or a default.
//! - `Milliseconds::Fn`: reads a millisecond timeout argument or a default.
//! - `Split_Arguments::Fn`: splits a whitespace-separated argument string.
//! - `Parse_Environment::Fn`: parses `KEY=VALUE;KEY2=VALUE2` into explicit
//!   environment entries; a malformed entry is refused.
//! - `Parse_Paths::Fn`: splits a comma-separated path list for Git
//!   stage/unstage.
//!
//! ## Limits
//!
//! - Pure argument readers and parsers; they never launch anything.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Argument;

pub mod Argument_Or;

pub mod Milliseconds;

pub mod Parse_Environment;

pub mod Parse_Paths;

pub mod Split_Arguments;
