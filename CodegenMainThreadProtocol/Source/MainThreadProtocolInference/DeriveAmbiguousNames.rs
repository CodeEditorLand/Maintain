//! # CodegenMainThreadProtocol::MainThreadProtocolInference::DeriveAmbiguousNames: one public inference leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::DeriveAmbiguousNames` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Derive the minimal ambiguity set from Mountain's accepted wires.
///
/// A bare name becomes shape-qualified when Mountain accepts
/// `<Shape>.<bare>` (or `<Shape>.$<bare>`) and either the bare name is shared
/// by several upstream shapes while a handler accepts it, or the bare literal
/// appears in more than one non-route Mountain source (a wire collision such
/// as `clear` or `show`).
pub fn Fn(
	Upstream: &BBTreeMap<String, (String, String, Method_Fact)>,

	Index: &MountainIndex,
) -> BBTreeSet<String> {
	let mut BareShapes: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		BareShapes
			.entry(Method.strip_prefix('$').unwrap_or(Method).to_string())
			.or_default()
			.insert(Shape.clone());
	}

	let mut Out: BBTreeSet<String> = BBTreeSet::new();

	for (Bare, Shapes) in BareShapes {
		let mut Qualified = false;

		for Shape in &Shapes {
			if Index.Literals.contains_key(&format!("{Shape}.{Bare}"))
				|| Index.Literals.contains_key(&format!("{Shape}.${Bare}"))
			{
				Qualified = true;
			}
		}

		if !Qualified {
			continue;
		}

		let mut HandlerDomains: BBTreeSet<String> = BBTreeSet::new();

		let mut SourceDomains: BBTreeSet<String> = BBTreeSet::new();

		if let Some(Files) = Index.Literals.get(&Bare) {
			for File in Files {
				if !File.ends_with("/dispatcher/routes.rs") {
					SourceDomains.insert(SourceDomain(File));
				}

				if IsHandler(File) {
					HandlerDomains.insert(SourceDomain(File));
				}
			}
		}

		if (Shapes.len() > 1 && !HandlerDomains.is_empty())
			|| (SourceDomains.len() > 1)
		{
			Out.insert(Bare);
		}
	}

	Out
}


use super::IsHandler::Fn as IsHandler;
use super::SourceDomain::Fn as SourceDomain;
use super::MountainIndex::Struct as MountainIndex;
use super::Method_Fact::Type as Method_Fact;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
