//! # Identity::Render::Address: the axes a name needs and a build cannot derive
//!
//! ## What this is
//!
//! The five readable axes of the standard's logical build address - form,
//! edition, evaluation, target and artifact role - supplied by the caller
//! instead of being derived from the record.
//!
//! ## Why it exists
//!
//! `Product` and `Version` are facts the record already holds. These five are
//! not: a target triple is a compilation input whose digest is in the record
//! but whose spelling is not, an edition and an evaluation are declared
//! intents, and an artifact role belongs to a file that does not exist yet.
//! Passing them in keeps the record sealed - a record that carried them would
//! make the name byte-affecting, and a name must never move a build key.
//!
//! ## What it refuses
//!
//! - A default: every axis is stated by the caller, because a guessed edition
//!   or evaluation would be a naming authority in disguise.
//! - A free-form string: each axis is one of the standard's words, and this
//!   type holds the word rather than an enum, because the set grows with the
//!   standard and a closed enum here would refuse a word the standard allows.

/// The readable axes of one build address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Desktop, Server, Agent, Web, CLI or Library.
	pub Form:String,

	/// Stock, Native, Hybrid or Custom.
	pub Edition:String,

	/// Reference, Candidate, Mock, Probe or Release.
	pub Evaluation:String,

	/// The target triple the build was made for.
	pub Target:String,

	/// Installer, Portable, Executable, Symbols, Manifest, SBOM, Provenance,
	/// EvaluationReport or Delta.
	pub ArtifactRole:String,
}
