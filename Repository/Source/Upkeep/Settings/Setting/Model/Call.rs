//! # Repository::Upkeep::Settings::Setting::Model::Call: one `gh api` call

/// One `gh api` call: method, path suffix, and the fields it sends.
#[derive(Clone)]
pub struct ModelCall {
	/// The HTTP method of the call.
	pub Method: &'static str,

	/// The API path suffix under `repos/<owner>/<repository>/`, or empty for
	/// the starred-repository call.
	pub Path: &'static str,

	/// The `-f key=value` pairs the call sends.
	pub Field: &'static [(&'static str, &'static str)],
}

/// Validates one ModelCall row: Path is required.
pub fn Validate_ModelCall(Body: &ModelCall) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("RepositoryModelCall: Path is required"));
	}

	Ok(())
}

// Canonical RepositoryModelCall Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelCallKind,
	"RepositoryModelCall",
	ModelCall,
	Columns = ["Method", "Path", "Field"],
	Validate = Validate_ModelCall
);

/// Canonical Container row for one ModelCall.
pub type ModelCallContainer = Carrier::Row<ModelCallKind>;

impl ModelCall {
	/// Wraps this ModelCall row as one canonical Container row.
	pub fn As_Container(&self) -> ModelCallContainer {
		ModelCallContainer::From_Body(
			format!("RepositoryModelCall:{}", self.Path),
			self.clone(),
		)
	}
}
