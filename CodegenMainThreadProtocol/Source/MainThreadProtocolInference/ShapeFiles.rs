//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ShapeFiles: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ShapeFiles` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Upstream: &BBTreeMap<String, (String, String, Method_Fact)>,

	Index: &MountainIndex,
) -> BBTreeMap<String, BBTreeSet<String>> {
	let Shapes = ShapeMethods(Upstream);

	let mut Out: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Shape in Shapes.keys() {
		let Core = Shape
			.strip_prefix("MainThread")
			.unwrap_or(Shape)
			.strip_suffix("Shape")
			.unwrap_or(Shape)
			.to_ascii_lowercase();

		let mut Files: BBTreeSet<String> = BBTreeSet::new();

		for (File, Text) in &Index.Files {
			if !IsHandler(File) {
				continue;
			}

			let Relative = RelativeSourcePath(File);

			let WebviewAlias = (Core == "webviewpanels"
				|| Core == "webviewviews")
				&& Relative.contains("/webview/");

			if Text.contains(Shape)
				|| Text.contains(&format!("{Shape}."))
				|| Relative.contains(&format!("/{Core}/"))
				|| Relative.ends_with(&format!("/{Core}.rs"))
				|| WebviewAlias
			{
				Files.insert(File.clone());
			}
		}

		Out.insert(Shape.clone(), Files);
	}

	Out
}


use super::IsHandler::Fn as IsHandler;
use super::ShapeMethods::Fn as ShapeMethods;
use super::RelativeSourcePath::Fn as RelativeSourcePath;
use super::MountainIndex::Struct as MountainIndex;
use super::Method_Fact::Type as Method_Fact;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
