//! # MaintainDeclaration::Assembly: the Maintain Element's Composite assembly
//!
//! ## Contract
//!
//! - `Element_Assembly!`: declares Maintain's Composite assembly with twelve
//!   materials, requiring `filesystem` and providing `maintenance`.
//! - `MUST` every material's Operation stays inside its Division and every
//!   material key is unique.
//! - Refuses a material whose Operation is outside its Division when the macro
//!   expands (mechanism: macro expansion).
//! - Refuses an unnamed material or a duplicate key when the macro expands
//!   (mechanism: macro expansion).
//!
//! ## Limits
//!
//! - Declaration only: the backplane folds the named materials into the Element
//!   graph; this file runs no assembly step.

Compositional::Element_Assembly! {
	Name: "Maintain",

	Materials: [
		("Code", Notation, "Encode", "source", "tokens"),

		("Knowledge", Reason, "Extract", "source", "facts"),

		("Reconcile", Evidence, "Verify", "facts", "verdict"),

		("Repository", Archive, "Index", "root", "tree"),

		("Manifest", Notation, "Encode", "tree", "manifest"),

		("Build", Motion, "Invoke", "request", "artifact"),

		("Test", Evidence, "Verify", "suite", "verdict"),

		("Release", Formation, "Specialise", "parts", "release"),

		("Policy", Formation, "Constrain", "rule", "decision"),

		("Plan", Formation, "Resolve", "inputs", "plan"),

		("Query", Reason, "Query", "database", "answer"),

		("Documentation", Notation, "Encode", "source", "document")
	],

	Requires: ["filesystem"],

	Provides: ["maintenance"],
}
