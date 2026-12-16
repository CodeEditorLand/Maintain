//! # Identity::Configuration: the parameters a compilation actually used
//!
//! ## What this is
//!
//! The readable configuration of one compilation - target, host, profile,
//! optimisation, debug level, panic strategy, target features, the rustflags
//! that reached the compiler, and the compiler's own identity - together with
//! the list of inputs the capture could not observe.
//!
//! ## Why it exists
//!
//! Two builds of one revision with one lockfile can still differ in what they
//! compiled: a different target, a different optimisation level, a different
//! panic strategy. Without this domain those builds would share a key, and the
//! key would be wrong about the only thing that changed. The `Unresolved` list
//! is part of the value rather than a comment, so the seal covers the honesty
//! claim as well as the facts.
//!
//! ## What it refuses
//!
//! - A guessed parameter: a variable Cargo does not set is a refusal, not a
//!   default, because a default that is wrong is indistinguishable from a fact.
//! - A silent gap: `linker`, `lto`, `codegen-units`, the native toolchain and
//!   generated sources are named as unresolved until a card captures them.
//! - A wall clock: nothing here reads the time.
//! - A path: no field states a local directory, so a moved checkout keeps its
//!   configuration.
//!
//! Exports: `Struct`, the readable configuration; its relations read and digest
//! it.

pub mod Digest;

pub mod Read;

/// One compilation's parameters, as a value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The target triple the build was made for.
	pub Target:String,

	/// The triple the compiler itself runs on.
	pub Host:String,

	/// The Cargo profile name, `debug` or `release`.
	pub Profile:String,

	/// The optimisation level Cargo resolved.
	pub OptLevel:String,

	/// The debug information setting Cargo resolved.
	pub Debug:String,

	/// The panic strategy the target resolved.
	pub Panic:String,

	/// The enabled target features, sorted.
	pub Features:Vec<String>,

	/// The encoded rustflags that reached the compiler, or the empty string.
	pub Rustflags:String,

	/// The compiler's release and commit, as `rustc -vV` reports them.
	pub Rustc:String,

	/// The inputs this capture could not observe, named rather than omitted.
	pub Unresolved:Vec<String>,
}

impl super::Canonical::sealed::Sealed for Struct {}

impl super::Canonical::Value for Struct {}
