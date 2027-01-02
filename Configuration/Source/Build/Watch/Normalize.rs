//! # Build::Watch::Normalize: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Normalize` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Root-relative slash-normalized path of one changed path, or `None` when it
/// is outside `Root`, not a normal relative path, too long or skipped.
pub fn Fn(Root: &Path, Path: &Path) -> Option<String> {
	let Raw = Hosted::Path::Slash::Fn(&Path.to_string_lossy());

	if Raw.is_empty() || Raw.len() > Maximum_Path_Length {
		return None;
	}

	let Root_Text = Hosted::Path::Slash::Fn(&Root.to_string_lossy());

	let Root_Trimmed = Root_Text.trim_end_matches('/');

	let Absolute = Path.is_absolute()
		|| Raw.starts_with('/')
		|| (Raw.len() > 1 && Raw.as_bytes().get(1) == Some(&b':'));

	let Relative = if Absolute {
		if Root_Trimmed.is_empty() {
			return None;
		}

		let Head = Raw.get(..Root_Trimmed.len())?;

		let Same = if cfg!(windows) {
			Head.eq_ignore_ascii_case(Root_Trimmed)
		} else {
			Head == Root_Trimmed
		};

		if !Same {
			return None;
		}

		let Rest = Raw.get(Root_Trimmed.len()..)?;

		if !Rest.starts_with('/') {
			return None;
		}

		Rest.to_string()
	} else {
		Raw
	};

	let mut Parts: Vec<&str> = Vec::new();

	for Part in Relative.split('/') {
		match Part {
			"" | "." => {},

			".." => return None,

			Other => {
				if Other.contains(':') || Other.contains('\0') {
					return None;
				}

				Parts.push(Other);
			},
		}
	}

	if Parts.is_empty() {
		return None;
	}

	let Joined = Parts.join("/");

	if Skipped(&Joined) {
		return None;
	}

	Some(Joined)
}


use super::Skipped::Fn as Skipped;
use super::Maximum_Path_Length::Const as Maximum_Path_Length;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
