//! # CodegenMainThreadProtocol::MainThreadProtocolInference::WireCandidates: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::WireCandidates` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Shape: &str,

	Method: &str,

	Index: &MountainIndex,

	ShapeFiles: &BBTreeMap<String, BBTreeSet<String>>,

	AllShapeMethods: &BBTreeMap<String, BBTreeSet<String>>,

	Ambiguous: &BBTreeSet<String>,

	SCMSurfaces: &BBTreeSet<String>,
) -> BBTreeMap<String, BBTreeSet<String>> {
	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	let Default = DefaultWire(Shape, Method, Ambiguous, SCMSurfaces);

	let mut Candidates: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	let mut Excluded: BBTreeSet<String> = BBTreeSet::new();

	for Value in [
		Default.as_str(),
		Bare,
		&format!("${Bare}"),
		&format!("{Shape}.{Bare}"),
		&format!("{Shape}.{Method}"),
		&format!("$scm:{Bare}"),
	] {
		Excluded.insert(Value.to_string());
	}

	if let Some(Methods) = AllShapeMethods.get(Shape) {
		for Each in Methods {
			Excluded.insert(Each.clone());

			Excluded.insert(format!("${Each}"));
		}
	}

	let Files = ShapeFiles.get(Shape);

	let mut Add = |Wire: &str, Source: String| {
		if Wire.is_empty() || Excluded.contains(Wire) || !IsWireShaped(Wire) {
			return;
		}

		Candidates.entry(Wire.to_string()).or_default().insert(Source);
	};

	for Arm in &Index.Arms {
		if !Files.map(|Each| Each.contains(&Arm.File)).unwrap_or(false) {
			continue;
		}

		let HasMethod = Arm.Literals.iter().any(|Literal| {
			Literal == Method
				|| Literal == Bare
				|| Literal == &format!("${Bare}")
				|| Literal == &format!("{Shape}.{Bare}")
				|| Literal == &format!("{Shape}.{Method}")
		});

		if HasMethod {
			for Literal in &Arm.Literals {
				Add(Literal, format!("arm:{}:{}", Arm.File, Arm.Line));
			}
		} else {
			for Literal in &Arm.Literals {
				if IsWireShaped(Literal) && TokensMatch(Method, Literal) {
					Add(
						Literal,
						format!("token-arm:{}:{}", Arm.File, Arm.Line),
					);
				}
			}
		}
	}

	for Key in [Bare.to_string(), format!("${Bare}")] {
		if let Some(Routes) = Index.RouteAliases.get(&Key) {
			for Route in Routes {
				if let Some(Literals) = Index.RouteGroups.get(Route) {
					for Literal in Literals {
						Add(Literal, format!("route:{Route}"));
					}
				}
			}
		}
	}

	if Shape == "MainThreadFileSystemShape" {
		let FSWire = format!("fs.{Bare}");

		if Index.Literals.contains_key(&FSWire) {
			Add(&FSWire, format!("vocabulary:{FSWire}"));
		}
	}

	for Comment in &Index.Comments {
		if !Files.map(|Each| Each.contains(&Comment.File)).unwrap_or(false) {
			continue;
		}

		if !Comment.Text.contains(Shape) {
			continue;
		}

		if !Comment.Text.contains(Method)
			&& !Comment.Text.contains(Bare)
			&& !Comment.Text.contains(&format!("${Bare}"))
		{
			continue;
		}

		let Strong = Comment.Text.contains("canonical")
			|| Comment.Text.contains("wire name")
			|| Comment.Text.contains("Relay maps");

		for Arm in &Index.Arms {
			if Arm.File == Comment.File
				&& Arm.Line >= Comment.End
				&& Arm.Line <= Comment.End + 7
			{
				for Literal in &Arm.Literals {
					if IsWireShaped(Literal)
						&& (Strong || TokensMatch(Method, Literal))
					{
						Add(
							Literal,
							format!("comment->arm:{}:{}", Arm.File, Arm.Line),
						);
					}
				}
			}
		}

		for Backticked in ExtractBackticked(&Comment.Text) {
			if IsWireShaped(&Backticked)
				&& Index.Literals.contains_key(&Backticked)
				&& (Strong || TokensMatch(Method, &Backticked))
			{
				Add(
					&Backticked,
					format!("comment:{}:{}", Comment.File, Comment.Start),
				);
			}
		}
	}

	if Shape == "MainThreadFileSystemShape" {
		let FSCandidates: BBTreeSet<String> = Candidates
			.keys()
			.filter(|Wire| Wire.starts_with("fs."))
			.cloned()
			.collect();

		if !FSCandidates.is_empty() {
			Candidates.retain(|Wire, _| FSCandidates.contains(Wire));
		}
	}

	Candidates
}


use super::TokensMatch::Fn as TokensMatch;
use super::IsWireShaped::Fn as IsWireShaped;
use super::DefaultWire::Fn as DefaultWire;
use super::ExtractBackticked::Fn as ExtractBackticked;
use super::Arm::Struct as Arm;
use super::Comment::Struct as Comment;
use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
