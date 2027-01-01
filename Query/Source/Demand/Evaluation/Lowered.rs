//! # Query::Demand::Evaluation::Lowered: the tracked projection-or-refusal envelope

/// The tracked result: a projection, or the reason it was refused.
///
/// Salsa memoises a value, so the fallible outcome is carried inside one
/// serialisable envelope rather than in the tracked signature. A tracked
/// function returning `Result` would have to prove `Update` for the error type;
/// the envelope keeps the refusal reason without that constraint.
#[derive(Serialize, Deserialize)]
pub(in crate::Demand) enum EvaluationLowered {

	/// A lowered projection serialised as JSON.
	Projection(Projection),

	/// A refusal reason serialised as JSON.
	Refused(String),
}

use serde::{Deserialize, Serialize};

use ::DeriveEditor::Editor::Project::Contract::Projection::ContractProjection as Projection;
