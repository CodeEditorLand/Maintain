//! # ToolsCore::BuildConfig::Code_Text: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Code_Text` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Strip line and block comments so contract prose does not trip token scans.
pub(super) fn Fn(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	let mut Out = String::with_capacity(Text.len());

	let mut At = 0usize;

	while At < Bytes.len() {
		if Bytes[At] == b'/' && At + 1 < Bytes.len() && Bytes[At + 1] == b'/' {
			while At < Bytes.len() && Bytes[At] != b'\n' {
				At += 1;
			}

			continue;
		}

		if Bytes[At] == b'/' && At + 1 < Bytes.len() && Bytes[At + 1] == b'*' {
			At += 2;

			while At + 1 < Bytes.len()
				&& !(Bytes[At] == b'*' && Bytes[At + 1] == b'/')
			{
				At += 1;
			}

			At = (At + 2).min(Bytes.len());

			continue;
		}

		let Ch = Text[At..].chars().next().unwrap_or(' ');

		Out.push(Ch);

		At += Ch.len_utf8();
	}

	Out
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
