//! # Maintain::Assembly: the Maintain Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Maintain: the materials it implements and the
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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Maintain implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New("Code", Division::Notation, "Encode", "source", "tokens"),
		Material::New(
			"Knowledge",
			Division::Reason,
			"Extract",
			"source",
			"facts",
		),
		Material::New(
			"Reconcile",
			Division::Evidence,
			"Verify",
			"facts",
			"verdict",
		),
		Material::New("Repository", Division::Archive, "Index", "root", "tree"),
		Material::New(
			"Manifest",
			Division::Notation,
			"Encode",
			"tree",
			"manifest",
		),
		Material::New(
			"Build",
			Division::Motion,
			"Invoke",
			"request",
			"artifact",
		),
		Material::New("Test", Division::Evidence, "Verify", "suite", "verdict"),
		Material::New(
			"Release",
			Division::Formation,
			"Specialise",
			"parts",
			"release",
		),
		Material::New(
			"Policy",
			Division::Formation,
			"Constrain",
			"rule",
			"decision",
		),
		Material::New("Plan", Division::Formation, "Resolve", "inputs", "plan"),
		Material::New("Query", Division::Reason, "Query", "database", "answer"),
		Material::New(
			"Documentation",
			Division::Notation,
			"Encode",
			"source",
			"document",
		),
	]
}

/// The Division/Operation address of each material Maintain implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Maintain's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Maintain",
		&Materials(),
		&["filesystem"],
		&["maintenance"],
	)
}

/// Fold Maintain's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
