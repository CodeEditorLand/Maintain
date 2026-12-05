
//! # Update::Plan::Intent: which pass a plan serves
//!
//! ## What this is
//!
//! A closed enum of the three passes a plan can serve: move the versions,
//! write only what the policy decides, or install what the manifests
//! already declare.
//!
//! ## Why it exists
//!
//! Three verbs build a plan and each one asks the same three questions in a
//! different order. Spelling that as a variant means the builder cannot
//! reach a pass nobody asked for, and a new intent is one variant plus one
//! arm the compiler insists on.
//!
//! The intent is not the verb. `Apply` runs whatever a plan decided, so the
//! verb and the intent are different questions and this type answers only
//! the second one.
//!
//! ## What it refuses
//!
//! - A string: the three passes are a closed set, so a fourth cannot be
//!   invented at a call site.
//! - Behaviour: an intent names what the plan is for, never how to build
//!   it.
//! - A mode: the mode says who decides a version, the intent says what the
//!   run is doing; they are separate questions.

/// Which pass a plan serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Move the versions: the commands first, then the writes.
	Update,

	/// Write only the versions Land decides itself.
	Pin,

	/// Install what the manifests already declare.
	Install,
}
