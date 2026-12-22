//! # Feature: the mechanism graph, resolved to a Cargo feature list
//!
//! ## Contract
//!
//! - `Graph`: the constant table of mechanisms and their direct requirements.
//! - `Known() -> Vec<&'static str>`: every mechanism in `Graph`, sorted.
//! - `Resolve(Required:&[&str]) -> Result<Vec<String>, String>`: the transitive
//!   closure of `Required`, sorted and deduplicated.
//! - `Line(Required:&[&str]) -> Result<String, String>`: the comma-separated
//!   feature list a manifest or command line takes.
//! - `Manifest(Required:&[&str], Path:&str) -> Result<String, String>`: the
//!   `[build-dependencies]` line for one Element's manifest.
//! - `MUST` refuse an empty request, an unknown mechanism and a graph that does
//!   not terminate within depth 32 (mechanism: `Result` `Err` arms).
//!
//! ## Limits
//!
//! - Does not write a manifest; `Manifest` only returns the line.
//! - Detects a cycle by a depth cap of 32, not by exact cycle tracking.
//! - Has no dependencies of its own.
//!
//! Because: a generated graph would need a build step of its own, which is
//! the problem this module exists to avoid.
//!
//! Cohesive mechanism: `Graph`, `Known`, `Resolve`, `Line`, `Manifest` and
//! `Closure` share the one mechanism table; splitting would duplicate or hide
//! it.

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
///
/// # Errors
///
/// Returns `Err` when the request is empty or names an unknown mechanism, or
/// when the closure exceeds depth 32.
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
///
/// Refuses an unknown name and a recursion depth above 32 (mechanism:
/// `Result` `Err` arms).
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
///
/// # Errors
///
/// Returns `Err` for the same reasons as `Resolve`.
pub fn Line(Required:&[&str]) -> Result<String, String> {

	Ok(Resolve(Required)?.join(","))
}

/// The `[build-dependencies]` line for one Element's manifest.
///
/// Emitted rather than written: the manifest belongs to the Element, and a tool
/// that rewrote it would be making a construction decision on the Element's
/// behalf.
///
/// # Errors
///
/// Returns `Err` for the same reasons as `Resolve`.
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
