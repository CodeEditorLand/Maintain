//! # Codegen::Product::Merge: merge the `Product*` variables in
//!
//! ## What this is
//!
//! The merge: read the current document, overlay the resolved `Product*`
//! variables onto it, re-serialise it in the crate's tab-indented form, and
//! write it only when the text differs.
//!
//! ## Why it exists
//!
//! `product.json` is the one document every Element reads, and the build
//! used to produce it by sourcing `.env.Land*` in a shell and merging the
//! resolved variables in a Node one-liner. That made the document depend on
//! a shell's expansion rules and on a second interpreter. This pass reads
//! the same files, parses them without a shell, and writes the same merged
//! document, so the generator is one binary and one pass.
//!
//! Re-serialising normalises key order, which is the form the crate's
//! manifest writer already emits.
//!
//! ## What it refuses
//!
//! - A blind write: the file is written only when the merged text differs, so a
//!   pass that decided nothing leaves the tree untouched.
//! - A typed schema: every key the document already holds survives, because the
//!   overlay mutates the parsed value instead of rebuilding it.
//! - A second environment: the values come from `Product::Environment`, never
//!   from a second scan of the same files.
//!
//! Implementation detail: `Pick` and `Render` are used by `Fn` alone.

use std::{fs, path::Path};

use bbtree::unsync::BBTreeMap;
use serde::Serialize;

use crate::{
	Codegen::Emit,
	Runtime::Error::{Enum, Result::Type},
};
use super::Environment;

/// Merge the `Product*` variables into `product.json`.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<Emit::Struct> {
	let Values = Environment::Fn(LandRoot)?;

	let At = LandRoot.join("Element/Sky/Public/product.json");

	let Current = M!(fs::read_to_string(&At) |> Default);

	let mut Data = match serde_json::from_str::<serde_json::Value>(&Current) {
		Ok(Data) => Data,

		Err(_) => serde_json::json!({}),
	};

	if !Data.is_object() {
		Data = serde_json::json!({});
	}

	let Object = match Data.as_object_mut() {
		Some(Object) => Object,

		None => {
			return Err(Enum::Manifest(format!(
				"{}: not an object",
				At.display()
			)));
		},
	};

	let Short = Pick(&Values, "ProductNameShort", "FIDDEE");

	let Long = Pick(&Values, "ProductNameLong", "FIDDEE");

	// The five identity fields are DECLARED in `.env.Land` and were being
	// overwritten here by values derived from `ProductFlavor` - the tier
	// selection code, one letter per capability group. Two authorities, and the
	// derived one won: the declaration said `fiddee` and the bundle was named
	// `fiddee-IWTNMMMMMM`, with `.fiddee-IWTNMMMMMM` as the data folder, so a
	// user's settings would not survive a tier flip.
	//
	// A declaration that exists is the authority; this reads it. The defaults
	// below mirror `.env.Land` so an unset variable still yields a usable
	// identity rather than a name assembled from a build axis.
	Object.insert("nameShort".into(), serde_json::json!(Short));

	Object.insert("nameLong".into(), serde_json::json!(Long));

	Object.insert(
		"applicationName".into(),
		serde_json::json!(Pick(&Values, "ProductApplicationName", "fiddee")),
	);

	Object.insert(
		"dataFolderName".into(),
		serde_json::json!(Pick(&Values, "ProductDataFolderName", ".fiddee")),
	);

	// `sharedDataFolderName` is required by the product interface and read by
	// `appSharedDataHome`; the descriptor had no field for it. It follows
	// `dataFolderName` unless a dedicated key declares one, so the two folder
	// names cannot drift into two authorities.
	Object.insert(
		"sharedDataFolderName".into(),
		serde_json::json!(Pick(
			&Values,
			"ProductSharedDataFolderName",
			Pick(&Values, "ProductDataFolderName", ".fiddee")
		)),
	);

	Object.insert(
		"urlProtocol".into(),
		serde_json::json!(Pick(&Values, "ProductUrlProtocol", "fiddee")),
	);

	Object.insert(
		"serverApplicationName".into(),
		serde_json::json!(Pick(
			&Values,
			"ProductServerApplicationName",
			"fiddee-server"
		)),
	);

	Object.insert(
		"embedderIdentifier".into(),
		serde_json::json!(Pick(
			&Values,
			"ProductEmbedderIdentifier",
			"fiddee-desktop"
		)),
	);

	Object.insert(
		"version".into(),
		serde_json::json!(Pick(&Values, "ProductVersion", "1.118.0")),
	);

	Object.insert(
		"commit".into(),
		serde_json::json!(Pick(&Values, "ProductCommit", "dev")),
	);

	Object.insert(
		"quality".into(),
		serde_json::json!(Pick(&Values, "ProductQuality", "development")),
	);

	let Next = Render(&Data)?;

	let Changed = Next != Current;

	match DryRun {
		true => {},

		false => {
			if Changed {
				match At.parent() {
					Some(Parent) => {
						fs::create_dir_all(Parent)?;
					},

					None => {},
				}

				fs::write(&At, &Next)?;
			}
		},
	}

	println!(
		"product\t{}\t{}",
		At.display(),
		match Changed {
			true => "changed",
			false => "unchanged",
		}
	);

	Ok(Emit::Struct { Path:At, Changed })
}

/// One value from the resolved environment, or the fallback.
fn Pick<'a>(
	Environment:&'a BBTreeMap<String, String>,

	Key:&str,

	Fallback:&'a str,
) -> &'a str {
	match Environment.get(Key) {
		Some(Value) if !Value.is_empty() => Value.as_str(),

		_ => Fallback,
	}
}

/// Serialise a document with tab indentation and one trailing newline.
fn Render(Data:&serde_json::Value) -> Type<String> {
	let mut Out:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Out, Formatter);

	Data.serialize(&mut Writer)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	let mut Text = String::from_utf8(Out)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

	Text.push('\n');

	Ok(Text)
}
