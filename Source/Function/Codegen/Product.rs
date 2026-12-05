//=============================================================================//
// File Path: Element/Maintain/Source/Function/Codegen/Product.rs
//=============================================================================//
// Module: Product
//
// Brief Description: Merge the `Product*` variables into `product.json`.
//
// WHY THIS EXISTS:
// ================
//
// `product.json` is the one document every Element reads, and the build
// used to produce it by sourcing `.env.Land*` in a shell and merging the
// resolved variables in a Node one-liner. That made the document depend on
// a shell's expansion rules and on a second interpreter. This module reads
// the same files, parses them without a shell, and writes the same merged
// document, so the generator is one binary and one pass.
//
// The parse is deliberately small: `key=value`, `#` comments, single and
// double quotes, and `export` as an optional prefix. A value that needs
// shell expansion is refused with the key that needs it, because a
// generator that guessed would write a string the shell never produced.
//
// Re-serialising normalises key order, which is the form the crate's
// manifest writer already emits.
//
// WHAT IT REFUSES:
// ================
//
// - A shell: no value is re-parsed, so a `$` or a backtick outside single
//   quotes is a refusal rather than an empty expansion.
// - A blind write: the file is written only when the merged text differs,
//   so a pass that decided nothing leaves the tree untouched.
// - A typed schema: every key the document already holds survives, because
//   the overlay mutates the parsed value instead of rebuilding it.
//=============================================================================//

use std::{
	collections::BTreeMap,
	fs,
	path::{Path, PathBuf},
};

use serde::Serialize;

use crate::Interface::{
	Codegen::{Emit::Emit, Product::Product},
	Error::{Error, Result},
};

/// The root environment file, in the order the shell looked for it.
const Root:[&str; 2] = [".env.Land", ".env.Land.Sample"];

/// The domain overlays, in the order the shell sourced them.
const Overlay:[&str; 6] = [
	".Node",
	".Extensions",
	".PostHog",
	".Diagnostics",
	".Bundled",
	".Shim",
];

/// The caller variables the shell re-applied after every file.
const Caller:&[&str] = &[
	"Disable",
	"DisableUIFixes",
	"Trace",
	"Record",
	"Inspect",
	"Smoke",
	"Pack",
	"Boot",
	"Pick",
	"Require",
	"Ship",
	"Lodge",
	"Extend",
	"Probe",
	"Skip",
	"Mute",
	"Wire",
	"Install",
	"Authorize",
	"Beam",
	"Report",
	"Throttle",
	"Buffer",
	"Batch",
	"Cap",
	"Replay",
	"Ask",
	"Brand",
	"Pipe",
	"Emit",
	"Capture",
	"LandIsProduction",
];

/// Read every `.env.Land*` file and resolve one environment.
///
/// The order is the shell's: the root file, then the production root when
/// the caller asked for a production build, then each domain overlay and
/// its production sibling. The caller's own exported variables are applied
/// last, because `export TierIPC=Node` must still win.
pub fn Env(LandRoot:&Path) -> Result<BTreeMap<String, String>> {
	let mut Resolved:BTreeMap<String, String> = BTreeMap::new();

	match RootFile(LandRoot) {
		Some(At) => {
			Apply(&mut Resolved, &At)?;
		}

		None => {}
	}

	let Production = Production();

	if Production {
		match ProductionFile(LandRoot, "") {
			Some(At) => {
				Apply(&mut Resolved, &At)?;
			}

			None => {}
		}
	}

	for Each in Overlay {
		match OverlayFile(LandRoot, Each) {
			Some(At) => {
				Apply(&mut Resolved, &At)?;
			}

			None => {}
		}

		if Production {
			match ProductionFile(LandRoot, Each) {
				Some(At) => {
					Apply(&mut Resolved, &At)?;
				}

				None => {}
			}
		}
	}

	for (Key, Value) in std::env::vars() {
		if CallerKey(&Key) {
			Resolved.insert(Key, Value);
		}
	}

	Ok(Resolved)
}

/// Whether the caller asked for a production build.
pub fn Production() -> bool {
	let Node = std::env::var("NODE_ENV").unwrap_or_default();

	let Profile = std::env::var("Profile").unwrap_or_default();

	Node == "production"
		|| Profile.contains("release")
		|| Profile.contains("Release")
}

/// Read `product.json`, or refuse when it is not strict JSON.
pub fn Read(LandRoot:&Path) -> Result<Product> {
	let At = LandRoot.join("Element/Sky/Public/product.json");

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Data = serde_json::from_str(&Text).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Ok(Product {
		Path: At,
		Text,
		Data,
	})
}

/// Merge the `Product*` variables into `product.json`.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<Emit> {
	let Env = Env(LandRoot)?;

	let At = LandRoot.join("Element/Sky/Public/product.json");

	let Current = fs::read_to_string(&At).unwrap_or_default();

	let mut Data =
		match serde_json::from_str::<serde_json::Value>(&Current) {
			Ok(Data) => Data,
			Err(_) => serde_json::json!({}),
		};

	if !Data.is_object() {
		Data = serde_json::json!({});
	}

	let Object = match Data.as_object_mut() {
		Some(Object) => Object,
		None => {
			return Err(Error::Manifest(format!(
				"{}: not an object",
				At.display()
			)))
		}
	};

	let Short = Pick(&Env, "ProductNameShort", "FIDDEE");
	let Long = Pick(&Env, "ProductNameLong", "FIDDEE");
	let Flavor = Pick(&Env, "ProductFlavor", "IWTNMMMMMM");
	let Fallback = Pick(&Env, "ProductFlavor", "F8");

	let UseLong = Pick(&Env, "ProductFlavorLong", "false") == "true";

	let Application = match UseLong {
		true => format!("fiddee-{}", Fallback),
		false => format!("fiddee-{}", Flavor),
	};

	Object.insert("nameShort".into(), serde_json::json!(Short));
	Object.insert("nameLong".into(), serde_json::json!(Long));
	Object.insert(
		"applicationName".into(),
		serde_json::json!(Application),
	);
	Object.insert(
		"dataFolderName".into(),
		serde_json::json!(match UseLong {
			true => format!(".fiddee-{}", Fallback),
			false => format!(".fiddee-{}", Flavor),
		}),
	);
	Object.insert(
		"urlProtocol".into(),
		serde_json::json!(match UseLong {
			true => format!("fiddee-{}", Fallback),
			false => format!("fiddee-{}", Flavor),
		}),
	);
	Object.insert(
		"serverApplicationName".into(),
		serde_json::json!(match UseLong {
			true => format!("fiddee-{}-server", Fallback),
			false => format!("fiddee-{}-server", Flavor),
		}),
	);
	Object.insert(
		"embedderIdentifier".into(),
		serde_json::json!(match UseLong {
			true => format!("fiddee-{}-desktop", Fallback),
			false => format!("fiddee-{}-desktop", Flavor),
		}),
	);
	Object.insert(
		"version".into(),
		serde_json::json!(Pick(&Env, "ProductVersion", "1.118.0")),
	);
	Object.insert(
		"commit".into(),
		serde_json::json!(Pick(&Env, "ProductCommit", "dev")),
	);
	Object.insert(
		"quality".into(),
		serde_json::json!(Pick(&Env, "ProductQuality", "development")),
	);

	let Next = Render(&Data)?;

	let Changed = Next != Current;

	match DryRun {
		true => {}
		false => {
			if Changed {
				match At.parent() {
					Some(Parent) => {
						fs::create_dir_all(Parent)?;
					}

					None => {}
				}

				fs::write(&At, &Next)?;
			}
		}
	}

	println!(
		"product\t{}\t{}",
		At.display(),
		match Changed {
			true => "changed",
			false => "unchanged",
		}
	);

	Ok(Emit {
		Path: At,
		Changed,
	})
}

/// The root file the shell preferred, or none when neither is present.
fn RootFile(LandRoot:&Path) -> Option<PathBuf> {
	for Name in Root {
		let At = LandRoot.join(Name);

		if At.is_file() {
			return Some(At);
		}
	}

	None
}

/// One domain overlay, or its `.Sample` sibling.
fn OverlayFile(LandRoot:&Path, Suffix:&str) -> Option<PathBuf> {
	let Base = format!(".env.Land{}", Suffix);

	for Name in [Base.clone(), format!("{}.Sample", Base)] {
		let At = LandRoot.join(&Name);

		if At.is_file() {
			return Some(At);
		}
	}

	None
}

/// The production overlay for one domain, when it is present.
fn ProductionFile(LandRoot:&Path, Suffix:&str) -> Option<PathBuf> {
	let At = LandRoot.join(format!(".env.Land.Production{}", Suffix));

	match At.is_file() {
		true => Some(At),
		false => None,
	}
}

/// Read one file into the resolved map.
fn Apply(Resolved:&mut BTreeMap<String, String>, At:&Path) -> Result<()> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	for (Index, Raw) in Text.lines().enumerate() {
		Parse(Resolved, At, Index + 1, Raw)?;
	}

	Ok(())
}

/// Parse one line of a `.env.Land*` file.
fn Parse(
	Resolved:&mut BTreeMap<String, String>,
	At:&Path,
	Line:usize,
	Raw:&str,
) -> Result<()> {
	let Trimmed = Raw.trim();

	if Trimmed.is_empty() || Trimmed.starts_with('#') {
		return Ok(());
	}

	let Trimmed = match Trimmed.strip_prefix("export ") {
		Some(Rest) => Rest.trim_start(),
		None => Trimmed,
	};

	let (Key, Value) = match Trimmed.split_once('=') {
		Some(Pair) => Pair,
		None => {
			return Err(Error::Refused(format!(
				"{}:{}: not a key=value line",
				At.display(),
				Line
			)))
		}
	};

	let Key = Key.trim();

	if !ValidKey(Key) {
		return Err(Error::Refused(format!(
			"{}:{}: `{}` is not a variable name",
			At.display(),
			Line,
			Key
		)));
	}

	let Parsed = Literal(At, Line, Key, Value.trim())?;

	Resolved.insert(Key.to_string(), Parsed);

	Ok(())
}

/// Read one value, refusing anything a shell would have to expand.
fn Literal(At:&Path, Line:usize, Key:&str, Raw:&str) -> Result<String> {
	let Where = format!("{}:{}", At.display(), Line);

	match Raw.strip_prefix('"') {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once('"') {
				Some(Pair) => Pair,
				None => {
					return Err(Error::Refused(format!(
						"{}: unterminated double quote in `{}`",
						Where, Key
					)))
				}
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(Error::Refused(format!(
					"{}: trailing text after `{}`",
					Where, Key
				)));
			}

			return Unescape(&Where, Key, Body);
		}

		None => {}
	}

	match Raw.strip_prefix('\'') {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once('\'') {
				Some(Pair) => Pair,
				None => {
					return Err(Error::Refused(format!(
						"{}: unterminated single quote in `{}`",
						Where, Key
					)))
				}
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(Error::Refused(format!(
					"{}: trailing text after `{}`",
					Where, Key
				)));
			}

			return Ok(Body.to_string());
		}

		None => {}
	}

	let Value = match Raw.find(" #") {
		Some(Index) => &Raw[..Index],
		None => Raw,
	};

	let Value = Value.trim_end();

	if Value.contains('$') || Value.contains('`') {
		return Err(Error::Refused(format!(
			"{}: `{}` needs shell expansion; write it literally",
			Where, Key
		)));
	}

	Ok(Value.to_string())
}

/// Expand the escapes a double-quoted shell value understands.
fn Unescape(Where:&str, Key:&str, Body:&str) -> Result<String> {
	let mut Out = String::new();

	let mut Chars = Body.chars();

	while let Some(Ch) = Chars.next() {
		match Ch {
			'\\' => match Chars.next() {
				Some('n') => Out.push('\n'),
				Some('t') => Out.push('\t'),
				Some('r') => Out.push('\r'),
				Some('"') => Out.push('"'),
				Some('\\') => Out.push('\\'),
				Some('$') => Out.push('$'),
				Some('`') => Out.push('`'),
				Some(Other) => {
					Out.push('\\');
					Out.push(Other);
				}
				None => {
					return Err(Error::Refused(format!(
						"{}: trailing backslash in `{}`",
						Where, Key
					)))
				}
			},
			'$' | '`' => {
				return Err(Error::Refused(format!(
					"{}: `{}` needs shell expansion; escape it or use \
					 single quotes",
					Where, Key
				)))
			}
			Other => Out.push(Other),
		}
	}

	Ok(Out)
}

/// Whether a key is a shell variable name.
fn ValidKey(Key:&str) -> bool {
	let mut Chars = Key.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() || First == '_' => {}
		_ => return false,
	}

	Chars.all(|Ch| Ch.is_ascii_alphanumeric() || Ch == '_')
}

/// Whether the caller's own exported variable wins over the files.
fn CallerKey(Key:&str) -> bool {
	Key.starts_with("Tier")
		|| Key.starts_with("Product")
		|| Key.starts_with("Network")
		|| Caller.contains(&Key)
}

/// One value from the resolved environment, or the fallback.
fn Pick<'a>(
	Env:&'a BTreeMap<String, String>,
	Key:&str,
	Fallback:&'a str,
) -> &'a str {
	match Env.get(Key) {
		Some(Value) if !Value.is_empty() => Value.as_str(),
		_ => Fallback,
	}
}

/// Serialise a document with tab indentation and one trailing newline.
fn Render(Data:&serde_json::Value) -> Result<String> {
	let mut Out:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Out, Formatter);

	Data.serialize(&mut Writer)
		.map_err(|Cause| Error::Manifest(Cause.to_string()))?;

	let mut Text = String::from_utf8(Out)
		.map_err(|Cause| Error::Manifest(Cause.to_string()))?;

	Text.push('\n');

	Ok(Text)
}
