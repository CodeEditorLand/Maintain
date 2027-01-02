//! # GeneratorRegistry::Generator::Find_Generator_By_Verb: generator lookup by codegen verb
//!
//! ## Contract
//!
//! - `Fn`: generator lookup by codegen verb.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator`; the parent owns the shared contract.

/// Finds the registered generator row owning one codegen verb spelling.
pub fn Fn(
	Verb: &'static str,
) -> Option<&'static Generator> {
	Generators().iter().find(|Each| Each.Verb == Verb)
}

use crate::Generator::Struct as Generator;
use crate::Generator::Generators::Fn as Generators;
