//! # ToolsCore::NLS::Projection::Collect_Package_Rows: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Collect_Package_Rows` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Read every pinned `package.nls*.json` bundle into typed rows.
pub(super) fn Fn(Root: &Path) -> Result<Vec<PackageRow>, String> {
	let Base = Root.join(UPSTREAM_EXTENSIONS);

	let mut Rows = Vec::new();

	for Directory in Read_Sorted_Directories(&Base)? {
		let Some(Extension) =
			Directory.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		for File in Read_Sorted_Files(&Directory)? {
			let Some(Name) = File.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			let Some(Locale) = Locale_Of_File(Name) else {
				continue;
			};

			let Text = Hosted::Scan::File::Text(&File)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Value: serde_json::Value = serde_json::from_str(&Text)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Some(Object) = Value.as_object() else {
				return Err(format!(
					"{}: expected a JSON object of NLS entries",
					File.display()
				));
			};

			for (Key, Entry) in Object {
				let (Message, Comment) = match Entry {
					serde_json::Value::String(Message) => {
						(Message.clone(), String::new())
					},

					serde_json::Value::Object(Fields) => {
						let Some(Message) = Fields
							.get("message")
							.and_then(|Each| Each.as_str())
						else {
							continue;
						};

						let Comment = match Fields.get("comment") {
							Some(serde_json::Value::String(Comment)) => {
								Comment.clone()
							},

							Some(serde_json::Value::Array(Items)) => {
								Items
									.iter()
									.filter_map(|Each| Each.as_str())
									.collect::<Vec<_>>()
									.join("\n")
							},

							_ => String::new(),
						};

						(Message.to_string(), Comment)
					},

					_ => continue,
				};

				Rows.push(PackageRow {
					Extension: Extension.to_string(),

					Locale: Locale.to_string(),

					Key: Key.clone(),

					Message,

					Comment,
				});
			}
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Extension
			.cmp(&Right.Extension)
			.then_with(|| {
				(Left.Locale != "default").cmp(&(Right.Locale != "default"))
			})
			.then_with(|| Left.Locale.cmp(&Right.Locale))
			.then_with(|| Left.Key.cmp(&Right.Key))
	});

	Ok(Rows)
}


use super::Locale_Of_File::Fn as Locale_Of_File;
use super::Read_Sorted_Directories::Fn as Read_Sorted_Directories;
use super::Read_Sorted_Files::Fn as Read_Sorted_Files;
use super::Upstream_Extensions::Const as UPSTREAM_EXTENSIONS;
use super::PackageRow::Struct as PackageRow;

use std::path::{Path, PathBuf};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ArrayExpressionElement,
		BindingPattern,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
		VariableDeclarator,
	},
	Traverse::Visit,
};
use Common::Localization::LocaleLabels::LOCALE_LABELS;
