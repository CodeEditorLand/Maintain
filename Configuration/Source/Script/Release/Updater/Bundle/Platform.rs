//! # Script::Release::Updater::Bundle::Platform: The Tauri updater target string of one host triple, e.g.

/// The Tauri updater target string of one host triple, e.g.
/// `x86_64-apple-darwin` to `darwin-x86_64`.
pub(crate) fn Fn(Triple:&str) -> Type<String> {
	let Architecture = match Triple.split('-').next() {
		Some("x86_64") => "x86_64",

		Some("aarch64") => "aarch64",

		Some(Other) => {
			return Err(Enum::Refused(format!(
				"unsupported updater architecture: {Other}"
			)));
		},

		None => {
			return Err(Enum::Refused(format!(
				"unsupported updater target triple: {Triple}"
			)));
		},
	};

	let System = match Triple {
		Each if Each.contains("darwin") => "darwin",

		Each if Each.contains("windows") => "windows",

		Each if Each.contains("linux") => "linux",

		_ => {
			return Err(Enum::Refused(format!(
				"unsupported updater target triple: {Triple}"
			)));
		},
	};

	Ok(format!("{System}-{Architecture}"))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;
