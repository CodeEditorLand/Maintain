//! # Feature: the mechanism graph, resolved to a Cargo feature list
//!
//! ## What this is
//!
//! The dependency graph between Maintain's mechanisms, and the transitive
//! closure of a requested subset of them. Ask for `Oracle` and it answers
//! `Identity,Oracle`; ask for `Query` and it answers
//! `Derive,Identity,Knowledge,Oracle,Query`.
//!
//! ## Why it exists
//!
//! A `build.rs` cannot change the features of its own dependencies: Cargo
//! resolves the feature graph before it runs a build script, so by the time an
//! Element's build asks Maintain for something, Maintain has already been
//! compiled with whatever features its manifest named.
//!
//! That means the selection has to happen *before* Cargo, by a tool that does
//! not depend on the thing it is selecting. This is that tool: it has no
//! dependencies at all, so it compiles in seconds and can run first.
//!
//! The consequence is measurable. Maintain compiled whole costs about six and a
//! half minutes as a build dependency; an Element that needs only the observer
//! should not pay for the query engine, the knowledge database or the scripting
//! engine it never calls.
//!
//! ## What it refuses
//!
//! - An unknown mechanism: refused by name, never silently dropped, because a
//!   typo that resolved to the empty set would build an Element against a
//!   Maintain that has nothing in it.
//! - An empty requirement: refused, because "no mechanisms" is never what a
//!   caller meant.
//! - A cycle in the graph: refused rather than resolved, because the closure
//!   would depend on visit order.
//!
//! Implementation detail: the graph is a constant rather than a generated file.
//! It is small, it changes rarely, and a generated graph would need a build
//! step of its own - which is the problem this module exists to avoid.

/// One mechanism and the mechanisms it requires.
///
/// Order matters only for readability; `Resolve` sorts its answer.
pub const Graph:&[(&str, &[&str])] = &[
	("Identity", &[]),
	("Policy", &[]),
	("Knowledge", &["Identity"]),
	("Oracle", &["Identity"]),
	("Derive", &["Identity", "Oracle"]),
	("Query", &["Derive", "Identity", "Knowledge"]),
	("Codegen", &["Derive", "Knowledge"]),
	("Repository", &["Identity"]),
	("Build", &["Knowledge", "Repository"]),
	("Maintain", &["Build", "Codegen", "Policy", "Query", "Repository"]),
];

/// Every mechanism the graph knows, sorted.
pub fn Known() -> Vec<&'static str> {
	let mut Out:Vec<&'static str> = Graph.iter().map(|Each| Each.0).collect();

	Out.sort();

	Out
}

/// The mechanisms a request needs, transitively, sorted and deduplicated.
pub fn Resolve(Required:&[&str]) -> Result<Vec<String>, String> {
	match Required.is_empty() {
		true => {
			return Err("a feature request names at least one mechanism".into());
		},

		false => {},
	}

	let mut Out:Vec<String> = Vec::new();

	for Each in Required {
		Closure(Each, &mut Out, 0)?;
	}

	Out.sort();

	Out.dedup();

	Ok(Out)
}

/// Add one mechanism and everything it requires.
fn Closure(Name:&str, Into:&mut Vec<String>, Depth:u32) -> Result<(), String> {
	match Depth > 32 {
		true => {
			return Err(format!(
				"the mechanism graph does not terminate at {}",
				Name
			));
		},

		false => {},
	}

	let Dependencies = match Graph.iter().find(|Each| Each.0 == Name) {
		Some(It) => It.1,

		None => {
			return Err(format!(
				"unknown mechanism `{}`; known mechanisms are {}",
				Name,
				Known().join(", ")
			));
		},
	};

	Into.push(Name.to_string());

	for Each in Dependencies {
		Closure(Each, Into, Depth + 1)?;
	}

	Ok(())
}

/// The comma-separated feature list a manifest or command line takes.
pub fn Line(Required:&[&str]) -> Result<String, String> {
	Ok(Resolve(Required)?.join(","))
}

/// The `[build-dependencies]` line for one Element's manifest.
///
/// Emitted rather than written: the manifest belongs to the Element, and a tool
/// that rewrote it would be making a construction decision on the Element's
/// behalf.
pub fn Manifest(Required:&[&str], Path:&str) -> Result<String, String> {
	Ok(format!(
		"Maintain = {{ path = \"{}\", default-features = false, features = \
		 [{}] }}",
		Path,
		Resolve(Required)?
			.iter()
			.map(|Each| format!("\"{}\"", Each))
			.collect::<Vec<String>>()
			.join(", ")
	))
}
