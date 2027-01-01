//! # Derive::Registration::Project::Service: one service registration
//!
//! ## Contract
//!
//! - `ProjectService`: one registration reduced to four facts: `Service`,
//!   `Implementation`, `Lifecycle` and `Kind`.
//! - `MUST` keep `Kind` distinct: `Singleton` for `registerSingleton`,
//!   `Collection` for `services.set` (mechanism: field set by `Extract`).
//! - Refuses a resolved instance and a guessed lifecycle: a first or second
//!   argument that is not a name yields no record, and `Lifecycle` is
//!   `Unspecified` when a singleton states none (mechanism: `Option`/`return`
//!   in `Extract::Call::Record::Fn`).
//!
//! ## Limits
//!
//! - Does not say what the implementation does; a registration states intent,
//!   not instantiation.
//! - Does not validate `Lifecycle` against the container's allowed values.
//!
//! Because: the dependency-injection graph is the boundary Land intervenes
//! at, and a registration is its edge.

/// One service registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectService {
	/// The service identifier.
	pub Service: String,

	/// The implementing class, or the instance bound directly.
	pub Implementation: String,

	/// When the container creates it: the last segment of the third argument
	/// (e.g. `Eager`, `Delayed`, `Singleton`), `Instance` for a `services.set`
	/// binding, or `Unspecified` when a `registerSingleton` states none.
	pub Lifecycle: String,

	/// How the binding was made: `Singleton` for `registerSingleton`,
	/// `Collection` for a `services.set` binding.
	pub Kind: String,
}

/// Validates one ProjectService row: Kind is required.
pub fn Validate_ProjectService(Body: &ProjectService) -> Result<(), String> {
	if Body.Kind.trim().is_empty() {
		return Err(String::from("DeriveProjectService: Kind is required"));
	}

	Ok(())
}

// Canonical DeriveProjectService Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectServiceKind,
	"DeriveProjectService",
	ProjectService,
	Columns = ["Service", "Implementation", "Lifecycle", "Kind"],
	Validate = Validate_ProjectService
);

/// Canonical Container row for one ProjectService.
pub type ProjectServiceContainer = Carrier::Row<ProjectServiceKind>;

impl ProjectService {
	/// Wraps this ProjectService row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectServiceContainer {
		ProjectServiceContainer::From_Body(
			format!("DeriveProjectService:{}", self.Kind),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
