//! # Derive::Registration::Project::Service: one service registration
//!
//! ## What this is
//!
//! A `registerSingleton(Service, Implementation, InstantiationType.X)` call,
//! reduced to the three facts it states.
//!
//! ## Why it exists
//!
//! The dependency-injection graph is the boundary Land wants to intervene at.
//! A registration is the edge: a contract, the implementation that satisfies
//! it, and when the container creates it. None of that requires reading the
//! implementation's behaviour.
//!
//! ## What it refuses
//!
//! - A resolved instance: this is the registration, not an instantiation.
//! - A guessed lifecycle: an argument that does not name one yields no record.

use serde::{Deserialize, Serialize};

/// One service registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The service identifier.
	pub Service:String,

	/// The implementing class, or the instance bound directly.
	pub Implementation:String,

	/// When the container creates it: `Eager`, `Delayed` or `Singleton`.
	pub Lifecycle:String,

	/// How the binding was made: `Singleton` for `registerSingleton`,
	/// `Collection` for a `services.set(...)` binding.
	pub Kind:String,
}
