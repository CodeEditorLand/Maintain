//! # Maintain::Assembly: the Maintain Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Maintain: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Maintain into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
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
