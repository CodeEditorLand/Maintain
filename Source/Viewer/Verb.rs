//! # Viewer::Verb: the closed set of viewer-container operations
//!
//! ## What this is
//!
//! The two operations the `Maintain REPL --Publish` option dispatches:
//! `Publish` renders the container's files, `Run` builds the image and starts
//! it.
//!
//! ## Why it exists
//!
//! Publishing the viewer container is a `Maintain` CLI option, never a REPL
//! command. Naming the operations as variants means the parser accepts only
//! these two, the help text is the enum, and the dispatcher cannot reach a
//! branch that does not exist.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants.
//! - A lowercase command value: every variant states its `#[value(name)]`, so
//!   the command surface is PascalCase.
//! - Behaviour: an operation names what to do, never how.

use clap::ValueEnum;

/// One viewer-container operation the `Viewer` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// Render the viewer container's Dockerfile, .dockerignore and compose file.
	#[value(name = "Publish")]
	Publish,

	/// Build the viewer image and start it with docker.
	#[value(name = "Run")]
	Run,
}
