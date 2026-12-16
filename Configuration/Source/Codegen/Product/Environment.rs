//! # Codegen::Product::Environment: resolve the `.env.Land*` environment
//!
//! ## What this is
//!
//! The merge of every `.env.Land*` file into one map: the root file, the
//! production root, each domain overlay and its production sibling, then the
//! caller's own exported variables.
//!
//! ## Why it exists
//!
//! `product.json` is the one document every Element reads, and the build
//! used to produce it by sourcing `.env.Land*` in a shell. That made the
//! document depend on a shell's expansion rules and on a second
//! interpreter. This pass reads the same files and parses them without a
//! shell, so the generator is one binary and one pass.
//!
//! The parse is deliberately small: `key=value`, `#` comments, single and
//! double quotes, and `export` as an optional prefix. A value that needs
//! shell expansion is refused with the key that needs it, because a
//! generator that guessed would write a string the shell never produced.
//!
//! ## What it refuses
//!
//! - A shell: no value is re-parsed, so a `$` or a backtick outside single
//!   quotes is a refusal rather than an empty expansion.
//! - A guessed order: the files are read in the order the shell sourced them,
//!   so a later overlay still wins.
//! - A silent skip: a line that is not `key=value` names its file and line.
//!
//! Implementation detail: `RootFile`, `OverlayFile`, `ProductionFile`,
//! `Apply`, `Parse`, `Literal`, `Unescape`, `ValidKey` and `CallerKey` are
//! used by `Fn` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeMap;

use crate::Runtime::Error::{Enum, Result::Type};
use super::Production;

/// The root environment file, in the order the shell looked for it.
const Root:[&str; 2] = [".env.Land", ".env.Land.Sample"];

/// The domain overlays, in the order the shell sourced them.
const Overlay:[&str; 6] =
	[".Node", ".Extensions", ".PostHog", ".Diagnostics", ".Bundled", ".Shim"];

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

/// The double quote a shell string value is wrapped in.
///
/// Named once because three scanners below have to recognise it.
const Quote:char = '\u{22}';

/// Read every `.env.Land*` file and resolve one environment.
///
/// The order is the shell's: the root file, then the production root when
/// the caller asked for a production build, then each domain overlay and
/// its production sibling. The caller's own exported variables are applied
/// last, because `export TierIPC=Node` must still win.
pub fn Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>> {
	WithProduction(LandRoot, Production::Fn())
}

/// Resolve the same set with an explicit production answer, for callers whose
/// environment map carries `NODE_ENV`/`Profile` without exporting them into
/// this process.
pub fn WithProduction(
	LandRoot:&Path,

	Release:bool,
) -> Type<BBTreeMap<String, String>> {
	let mut Resolved:BBTreeMap<String, String> = BBTreeMap::new();

	match RootFile(LandRoot) {
		Some(At) => {
			Apply(&mut Resolved, &At)?;
		},

		None => {},
	}

	if Release {
		match ProductionFile(LandRoot, "") {
			Some(At) => {
				Apply(&mut Resolved, &At)?;
			},

			None => {},
		}
	}

	for Each in Overlay {
		match OverlayFile(LandRoot, Each) {
			Some(At) => {
				Apply(&mut Resolved, &At)?;
			},

			None => {},
		}

		if Release {
			match ProductionFile(LandRoot, Each) {
				Some(At) => {
					Apply(&mut Resolved, &At)?;
				},

				None => {},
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
fn Apply(Resolved:&mut BBTreeMap<String, String>, At:&Path) -> Type<()> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	for (Index, Raw) in Text.lines().enumerate() {
		Parse(Resolved, At, Index + 1, Raw)?;
	}

	Ok(())
}

/// Parse one line of a `.env.Land*` file.
fn Parse(
	Resolved:&mut BBTreeMap<String, String>,

	At:&Path,

	Line:usize,

	Raw:&str,
) -> Type<()> {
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
			return Err(Enum::Refused(format!(
				"{}:{}: not a key=value line",
				At.display(),
				Line
			)));
		},
	};

	let Key = Key.trim();

	if !ValidKey(Key) {
		return Err(Enum::Refused(format!(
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
fn Literal(At:&Path, Line:usize, Key:&str, Raw:&str) -> Type<String> {
	let Where = format!("{}:{}", At.display(), Line);

	match Raw.strip_prefix(Quote) {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once(Quote) {
				Some(Pair) => Pair,

				None => {
					return Err(Enum::Refused(format!(
						"{}: unterminated double quote in `{}`",
						Where, Key
					)));
				},
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(Enum::Refused(format!(
					"{}: trailing text after `{}`",
					Where, Key
				)));
			}

			return Unescape(&Where, Key, Body);
		},

		None => {},
	}

	match Raw.strip_prefix('\'') {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once('\'') {
				Some(Pair) => Pair,

				None => {
					return Err(Enum::Refused(format!(
						"{}: unterminated single quote in `{}`",
						Where, Key
					)));
				},
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(Enum::Refused(format!(
					"{}: trailing text after `{}`",
					Where, Key
				)));
			}

			return Ok(Body.to_string());
		},

		None => {},
	}

	let Value = match Raw.find(" #") {
		Some(Index) => &Raw[..Index],

		None => Raw,
	};

	let Value = Value.trim_end();

	if Value.contains('$') || Value.contains('`') {
		return Err(Enum::Refused(format!(
			"{}: `{}` needs shell expansion; write it literally",
			Where, Key
		)));
	}

	Ok(Value.to_string())
}

/// Expand the escapes a double-quoted shell value understands.
fn Unescape(Where:&str, Key:&str, Body:&str) -> Type<String> {
	let mut Out = String::new();

	let mut Chars = Body.chars();

	while let Some(Ch) = Chars.next() {
		match Ch {
			'\\' => {
				match Chars.next() {
					Some('n') => Out.push('\n'),

					Some('t') => Out.push('\t'),

					Some('r') => Out.push('\r'),

					Some(Quote) => Out.push(Quote),

					Some('\\') => Out.push('\\'),

					Some('$') => Out.push('$'),

					Some('`') => Out.push('`'),

					Some(Other) => {
						Out.push('\\');

						Out.push(Other);
					},

					None => {
						return Err(Enum::Refused(format!(
							"{}: trailing backslash in `{}`",
							Where, Key
						)));
					},
				}
			},

			'$' | '`' => {
				return Err(Enum::Refused(format!(
					"{}: `{}` needs shell expansion; escape it or use single \
					 quotes",
					Where, Key
				)));
			},

			Other => Out.push(Other),
		}
	}

	Ok(Out)
}

/// Whether a key is a shell variable name.
fn ValidKey(Key:&str) -> bool {
	let mut Chars = Key.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() || First == '_' => {},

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
