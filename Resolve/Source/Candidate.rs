//! # Resolve::Candidate: one ranked candidate
//!
//! ## Contract
//!
//! - `ResolveCandidate`: one ranked candidate: `ID`, `Symbol`, `Module` and `Dependents`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` ranks it.

/// One ranked candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveCandidate {

	/// The fact's own key.
	pub ID: String,

	/// The symbol the service is exposed as.
	pub Symbol: String,

	/// The module that declares the service.
	pub Module: String,

	/// How many services depend on this one.
	pub Dependents: usize,
}

/// Validates one ranked candidate: ID, Symbol and Module are required.
pub fn Validate_Candidate(Body: &ResolveCandidate) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Symbol.trim().is_empty()

		|| Body.Module.trim().is_empty()

	{
		return Err(format!(
			"resolve candidate `{}`: ID, Symbol and Module are required",

			Body.ID
		));
	}

	Ok(())
}

// Canonical resolve-candidate Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CandidateKind,

	"ResolveCandidate",

	ResolveCandidate,

	Columns = ["ID", "Symbol", "Module", "Dependents"],

	Validate = Validate_Candidate
);

/// Canonical Container row for one ranked candidate.
pub type CandidateContainer = Carrier::Row<CandidateKind>;

impl ResolveCandidate {

	/// Dependents measured in Containers (1 dependent = 1 C).
	pub fn Dependents_Count(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.Dependents as u64)
	}

	/// Wraps this candidate as one canonical Container row.
	pub fn As_Container(&self) -> CandidateContainer {
		CandidateContainer::From_Body(
			format!("ResolveCandidate:{}", self.ID),

			self.clone(),
		)
	}
}
