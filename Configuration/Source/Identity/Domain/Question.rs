//! # Identity::Domain::Question: the five questions this context answers
//!
//! ## What this is
//!
//! The closed set of domain names a digest can be separated by: revision,
//! dependency, composition, configuration and the whole build.
//!
//! ## Why it exists
//!
//! A domain used to be a string literal at the call site, so `Revision` and
//! `revision` were two namespaces and a typo was a new one - silently, because
//! the result was still 64 characters. Making the question an enum means the
//! compiler names every place that asks one, and adding a sixth question is a
//! variant every `match` answers for.
//!
//! ## What it refuses
//!
//! - A free-form name: the set is closed, so a caller cannot invent a question
//!   and give it a namespace.
//! - A case-folded spelling: `Revision` is the name, and a comparison that
//!   folded case would hide a second spelling of one question.
//! - A synonym: `Build` answers for the whole record and the four domains
//!   answer for its parts; a second word for either would let two namespaces
//!   claim one answer.

/// One question a digest answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Which source.
	Revision,

	/// Which dependency resolution.
	Dependency,

	/// Which selected implementations.
	Composition,

	/// Which compilation parameters.
	Configuration,

	/// Which build, over the whole record.
	Build,

	/// Which knowledge record.
	Knowledge,

	/// Which projection of the knowledge.
	Projection,
}

impl Enum {
	/// The word the namespace spells for this question.
	pub fn Text(&self) -> &'static str {
		match self {
			Enum::Revision => "Revision",

			Enum::Dependency => "Dependency",

			Enum::Composition => "Composition",

			Enum::Configuration => "Configuration",

			Enum::Build => "Build",

			Enum::Knowledge => "Knowledge",

			Enum::Projection => "Projection",
		}
	}
}
