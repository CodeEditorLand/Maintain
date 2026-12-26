//! # Derive::Registration::Project::Service: one service registration
//!
//! ## Contract
//!
//! - `Struct`: one registration reduced to four facts: `Service`,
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
pub struct Struct {

	/// The service identifier.
	pub Service:String,

	/// The implementing class, or the instance bound directly.
	pub Implementation:String,

	/// When the container creates it: the last segment of the third argument
	/// (e.g. `Eager`, `Delayed`, `Singleton`), `Instance` for a `services.set`
	/// binding, or `Unspecified` when a `registerSingleton` states none.
	pub Lifecycle:String,

	/// How the binding was made: `Singleton` for `registerSingleton`,
	/// `Collection` for a `services.set` binding.
	pub Kind:String,
}

use serde::{Deserialize, Serialize};
