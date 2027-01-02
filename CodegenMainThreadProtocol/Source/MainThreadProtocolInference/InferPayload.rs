//! # CodegenMainThreadProtocol::MainThreadProtocolInference::InferPayload: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::InferPayload` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Shape: &str,

	Method: &str,

	Fact: &Method_Fact,

	Index: &MountainIndex,
) -> Option<(Value, String)> {
	let Parameters = Params(Fact);

	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	if Shape == "MainThreadLanguageModelsShape" {
		for (Position, Param) in Parameters.iter().enumerate() {
			if ParamType(Param).contains("SerializableObjectWithBuffers")
				&& (Method.to_ascii_lowercase().contains("chat")
					|| Method.contains("ResponsePart"))
			{
				return Some((
					json!({ "ArgumentIndex": Position, "Kind": "ChatBuffers" }),
					format!(
						"facts:{Shape}/{Method}#param{Position}:SerializableObjectWithBuffers"
					),
				));
			}
		}
	}

	if Method.contains("ShowTextDocument")
		&& Parameters
			.iter()
			.any(|Param| ParamType(Param) == "ITextDocumentShowOptions")
	{
		return Some((
			json!({ "Kind": "ShowTextDocument" }),
			format!("facts:{Shape}/{Method}:ITextDocumentShowOptions"),
		));
	}

	if Shape == "MainThreadFileSystemShape" {
		if let Some(Fields) = {
			let Eliminated: Option<Vec<(&str, usize)>> = match Bare {
				"delete" => Some(vec![("uri", 0), ("path", 0), ("options", 1)]),

				"rename" | "copy" => {
					Some(vec![("from", 0), ("to", 1), ("options", 2)])
				},

				_ => None,
			};

			Eliminated
		} {
			if Fields.iter().all(|(_, Position)| *Position < Parameters.len())
				&& Index.FieldReads.contains("options")
			{
				let mut Map = Map::new();

				for (Field, Position) in Fields {
					Map.insert(Field.to_string(), json!(Position));
				}

				return Some((
					json!({ "Fields": Map, "Kind": "Object" }),
					format!("mountain:{}:field-readers", Bare),
				));
			}
		}
	}

	let Alias = |Name: &str| -> Option<Vec<String>> {
		match (Shape, Bare, Name) {
			(
				"MainThreadTerminalServiceShape",
				"registerProfileProvider",
				"id",
			) => Some(vec!["providerId".to_string()]),

			(
				"MainThreadTerminalServiceShape",
				"registerProfileProvider",
				"extensionIdentifier",
			) => Some(vec!["extensionId".to_string()]),

			(
				"MainThreadTerminalServiceShape",
				"unregisterProfileProvider",
				"id",
			) => Some(vec!["providerId".to_string()]),

			("MainThreadWorkspaceShape", "startTextSearch", "query") => {
				Some(vec!["pattern".to_string()])
			},

			_ => Some(vec![Name.to_string()]),
		}
	};

	if matches!(
		(Shape, Bare),
		("MainThreadCommandsShape", "registerCommand")
			| ("MainThreadMessageServiceShape", "showMessage")
			| ("MainThreadWorkspaceShape", "saveAll")
			| ("MainThreadWorkspaceShape", "startTextSearch")
			| ("MainThreadTerminalServiceShape", "registerProfileProvider")
			| ("MainThreadTerminalServiceShape", "unregisterProfileProvider")
	) && !Parameters.is_empty()
	{
		let mut Map = Map::new();

		for (Position, Param) in Parameters.iter().enumerate() {
			let Name = ParamName(Param);

			if let Some(Names) = Alias(&Name) {
				for Field in Names {
					if Index.FieldReads.contains(&Field) {
						Map.insert(Field, json!(Position));
					}
				}
			}
		}

		if !Map.is_empty() {
			return Some((
				json!({ "Fields": Map, "Kind": "Object" }),
				format!("mountain:{}:named-field-readers", Bare),
			));
		}
	}

	None
}


use super::Params::Fn as Params;
use super::ParamName::Fn as ParamName;
use super::ParamType::Fn as ParamType;
use super::MountainIndex::Struct as MountainIndex;
use super::Method_Fact::Type as Method_Fact;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
