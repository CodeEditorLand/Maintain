//! # Code::Form::Walk: walk the meaning graph from one declaration
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: walk the meaning
//!   graph: from a declaration, follow its extends and the type names its
//!   member signatures mention, up to depth 2, naming every unresolved
//!   reference as a hole.
//!
//! ## Limits
//!
//! - One leaf of `Code::Form`; the parent module owns the shared contract.

/// Walk the meaning graph: from a declaration, follow its extends and the type
/// names its member signatures mention, up to depth 2, naming every unresolved
/// reference as a hole.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Start = Rest.trim();

	if Start.is_empty() {
		println!("usage: walk <Name>");

		return Ok(());
	}

	let Rows = crate::Code::Lookup::Rows::Fn(Store)?;

	let Root =
		M!(Let_Some(Rows.iter().find(|Each| Each.Name == Start), Root, {
			println!("hole: `{Start}` is not in the schema");

			return crate::Code::Lookup::Hole::Fn(Store, Start);
		}));

	let Known:BBTreeMap<&str, &Store::Contract::Schema::Type> =
		Rows.iter().map(|Each| (Each.Name.as_str(), Each)).collect();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Edges:Vec<(String, String, String)> = Vec::new();

	let mut Holes:BBTreeSet<String> = BBTreeSet::new();

	let mut Queue:VecDeque<(String, u8)> = VecDeque::new();

	Seen.insert(Root.Name.clone());

	Queue.push_back((Root.Name.clone(), 0));

	while let Some((Name, Depth)) = Queue.pop_front() {
		if Depth >= 2 || Edges.len() >= 60 {
			continue;
		}

		let One = M!(Let_Some(Known.get(Name.as_str()), One, {
			continue;
		}));

		let mut Texts:Vec<(String, String)> = One
			.Extends
			.iter()
			.map(|Each| (String::from("extends"), Each.clone()))
			.collect();

		for Member in &One.Members {
			Texts.push((Member.Name.clone(), Member.Signature.clone()));
		}

		for (Via, Text) in Texts {
			for Token in super::Identifiers::Fn(&Text) {
				if Token == Name {
					continue;
				}

				match Known.get(Token.as_str()) {
					Some(Target) => {
						let Edge = format!(
							"{} → {} ({} {})",

							Name, Token, Target.Kind, Via
						);

						if !Edges.iter().any(|Each| Each.0 == Edge) {
							Edges.push((Edge, Name.clone(), Token.to_string()));
						}

						if Seen.insert(Token.to_string()) {
							Queue.push_back((Token.to_string(), Depth + 1));
						}
					},

					None => {
						if Token
							.chars()
							.next()
							.map(|Ch| Ch.is_uppercase())
							.unwrap_or(false)

							&& Token.len() > 2
							&& !Holes.contains(&Token)

						{
							Holes.insert(Token);
						}
					},
				}
			}
		}
	}

	println!(
		"walk {} → {} node(s), {} edge(s), {} unresolved name(s)",

		Root.Name,

		Seen.len(),

		Edges.len(),

		Holes.len()
	);

	for Edge in Edges.iter().take(40) {
		println!("  {}", Edge.0);
	}

	if Edges.len() > 40 {
		println!("  ... {} more edge(s)", Edges.len() - 40);
	}

	if !Holes.is_empty() {
		println!(
			"  holes (referenced, not in schema): {}",

			Holes.iter().take(12).cloned().collect::<Vec<_>>().join(", ")
		);
	}

	Ok(())
}

use std::{collections::VecDeque, path::Path};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
