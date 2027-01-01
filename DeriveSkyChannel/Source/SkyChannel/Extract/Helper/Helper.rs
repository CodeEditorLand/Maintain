//! # DeriveSkyChannel::SkyChannel::Extract::Helper::Helper: One `...::<Module>::Fn` path reference that may name an emitting helper.
//!
//! ## Contract
//!
//! - `HelperHelper`: one `...::<Module>::Fn` path reference that may name an
//!   emitting helper.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Helper`; the parent
//!   module owns the shared contract.

/// One `...::<Module>::Fn` path reference that may name an emitting helper.
#[derive(Clone)]
pub struct HelperHelper {
	/// The repository-relative file the reference was read from.
	pub File: String,

	/// The path segments before the final `Fn`.
	pub Path: Vec<String>,
}

/// Validates one HelperHelper row: File is required.
pub fn Validate_HelperHelper(Body: &HelperHelper) -> Result<(), String> {
	if Body.File.trim().is_empty() {
		return Err(String::from(
			"DeriveSkyChannelHelperHelper: File is required",
		));
	}

	Ok(())
}

// Canonical DeriveSkyChannelHelperHelper Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	HelperHelperKind,
	"DeriveSkyChannelHelperHelper",
	HelperHelper,
	Columns = ["File", "Path"],
	Validate = Validate_HelperHelper
);

/// Canonical Container row for one HelperHelper.
pub type HelperHelperContainer = Carrier::Row<HelperHelperKind>;

impl HelperHelper {
	/// Wraps this HelperHelper row as one canonical Container row.
	pub fn As_Container(&self) -> HelperHelperContainer {
		HelperHelperContainer::From_Body(
			format!("DeriveSkyChannelHelperHelper:{}", self.File),
			self.clone(),
		)
	}
}
