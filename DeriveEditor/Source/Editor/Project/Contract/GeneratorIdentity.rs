//! # DeriveEditor::Editor::Project::Contract::GeneratorIdentity: The identity of the program that wrote a projection.
//!
//! ## Contract
//!
//! - `Struct`: The identity of the program that wrote a projection.
//! - `Producer`: the producer program name (`Maintain`), the program that owns
//!   this leaf crate; `Current` names it rather than the library crate.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module owns
//!   the shared contract.

/// The identity of the program that wrote a projection.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The producer's crate name.
	pub Name:String,

	/// The producer's crate version.
	pub Version:String,

	/// The producer's build identity: a digest over its own declared inputs.
	///
	/// `unrecorded` is a value, not an absence: a plan that could not name its
	/// generator must not be treated as reusable evidence.
	pub Build:String,
}

/// The producer program that writes projections: the Maintain binary owns
/// this leaf crate, so the identity names the program, not the library.
pub const Producer:&str = "Maintain";

#[path = "GeneratorIdentity/Current.rs"]
pub mod Current;

#[path = "GeneratorIdentity/ImplDefault.rs"]
pub mod ImplDefault;

use serde::{Deserialize, Serialize};
