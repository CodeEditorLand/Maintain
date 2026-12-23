//! # Derive::Reverse::Sender: Mountain sender evidence for reverse keys
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Keys:&[String]) -> Type<BTreeMap<String, Vec<String>>>`:
//!   walk `Element/Mountain/Configuration/Source` for `.rs` files in sorted
//!   order, keep the files that name one of the reverse send helpers
//!   (`SendNotificationToSideCar`, `SendRequestToSideCar`, Vine
//!   `SendNotification::Fn` / `SendRequest::Fn`, `ProxyCocoon`,
//!   `SendCocoonNotification`, `SendDocumentMetadata`,
//!   `SendTerminalProviderRequest`, `Forward::Request_Method`,
//!   `Hierarchy::Request`, `FallbackMethod`, `DispatchSideCarRequest`), and
//!   record each route key whose quoted literal appears in that file.
//! - `MUST` return the file list per key sorted and slash-normalised relative
//!   to the Mountain source tree (mechanism: `sort` and `Relative`).
//! - Refuses an unreadable `.rs` file as `Enum::IO` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Phase 0 witness scan: it checks a helper marker in the file and the
//!   quoted key literal in the same file, not the exact argument position the
//!   `ReverseAudit.test.ts` extractor resolves. A key mentioned in an
//!   unrelated string of a sender file can therefore be attributed to it.
//! - Does not resolve `format!` or `Target::Enum::<Variant>` method expressions;
//!   those dynamic senders stay on the `HandTable`/`Policy` source path.
//! - Does not scan `Element/Vine`: Vine client helpers used by Mountain live
//!   under Mountain's `Vine/` subtree and are covered by the walk.
//!
//! Because: Phase 0 only needs a deterministic sender witness for `Source`;
//! Phase 1 replaces this with the full argument-resolution extractor.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::Runtime::Error::{Enum, Result::Type};

/// The Mountain source tree the witness scan reads.
const Mountain:&str = "Element/Mountain/Configuration/Source";

/// The reverse send helper names that mark a file as a sender file.
const Markers:&[&str] = &[
	"SendNotificationToSideCar",
	"SendRequestToSideCar",
	"SendNotification::Fn",
	"SendRequest::Fn",
	"SendNotification",
	"SendRequest",
	"ProxyCocoon",
	"SendCocoonNotification",
	"SendDocumentMetadata",
	"SendTerminalProviderRequest",
	"Forward::Request_Method",
	"Hierarchy::Request",
	"FallbackMethod",
	"DispatchSideCarRequest",
];

/// Witness every reverse key in the Mountain sender files.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read.
pub fn Fn(
	LandRoot:&Path,

	Keys:&[String],
) -> Type<BTreeMap<String, Vec<String>>> {
	let Root = LandRoot.join(Mountain);

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for File in Files {
		let Text = std::fs::read_to_string(&File).map_err(Enum::IO)?;

		if !Markers.iter().any(|Each| Text.contains(*Each)) {
			continue;
		}

		let Relative = Relative(&Root, &File);

		for Key in Keys {
			let Literal = format!("\"{Key}\"");

			if !Text.contains(Literal.as_str()) {
				continue;
			}

			let Entry = Out.entry(Key.to_string()).or_default();

			if !Entry.contains(&Relative) {
				Entry.push(Relative.clone());
			}
		}
	}

	for Each in Out.values_mut() {
		Each.sort();
	}

	Ok(Out)
}

/// Collect every `.rs` file under `Dir`, sorted per directory.
fn Walk(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Entries = match std::fs::read_dir(Dir) {
		Ok(Each) => Each,

		Err(_) => return,
	};

	let mut Paths:Vec<PathBuf> = Entries
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.path())
		.collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Walk(&Path, Out);
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
}

/// The slash-normalised path relative to `Root`.
fn Relative(Root:&Path, File:&Path) -> String {
	match File.strip_prefix(Root) {
		Ok(Each) => Each
			.components()
			.map(|One| One.as_os_str().to_string_lossy().to_string())
			.collect::<Vec<_>>()
			.join("/"),

		Err(_) => File.to_string_lossy().replace('\\', "/"),
	}
}
