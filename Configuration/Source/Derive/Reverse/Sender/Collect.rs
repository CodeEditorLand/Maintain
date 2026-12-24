//! # Derive::Reverse::Sender::Collect: Collect every reverse sender key in the Mountain source tree.
//!
//! ## Contract
//!
//! - `Fn`: Collect every reverse sender key in the Mountain source tree.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender`; the parent module owns the shared
//!   contract.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use crate::Derive::Reverse::Sender::Found::Struct as Found;
use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;
use crate::Derive::Reverse::Sender::Resolve::Add::Fn as Add;
use crate::Derive::Reverse::Sender::Resolve::Resolve_Method_Expr::Fn as Resolve_Method_Expr;
use crate::Derive::Reverse::Sender::Resolve::Resolve_Prefix::Fn as Resolve_Prefix;
use crate::Derive::Reverse::Sender::Scan::Find_Calls::Fn as Find_Calls;
use crate::Derive::Reverse::Sender::Scan::Mountain::Const as Mountain;
use crate::Derive::Reverse::Sender::Scan::Relative::Fn as Relative;
use crate::Derive::Reverse::Sender::Scan::Strip_Comments::Fn as Strip_Comments;
use crate::Derive::Reverse::Sender::Scan::Walk::Fn as Walk;
use crate::Runtime::Error::{Enum, Result::Type};

/// Collect every reverse sender key in the Mountain source tree.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read and `Enum::Manifest`
/// when a scan pattern does not compile.
pub fn Fn(LandRoot:&Path) -> Type<Found> {
	let Root = LandRoot.join(Mountain);

	let Patterns = Patterns::Fn()?;

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out = Found { Keys:BTreeMap::new(), Kinds:BTreeMap::new() };

	for File in Files {
		let Raw = std::fs::read_to_string(&File).map_err(Enum::IO)?;

		if !Patterns.Prefilter.is_match(&Raw) {
			continue;
		}

		let Text = Strip_Comments(&Raw);

		let Relative = Relative(&Root, &File);

		for Call in Find_Calls(&Text, &Patterns.Send) {
			if Call.Args.len() < 2 {
				continue;
			}

			if Call.Name == "ProxyCocoon" {
				if Call.Args.len() < 3 {
					continue;
				}

				let Prefix =
					Resolve_Prefix(&Call.Args[1], &Text, Call.Index, &Patterns);

				let Suffix = Resolve_Method_Expr(
					&Call.Args[2],
					&Text,
					Call.Index,
					&Patterns,
				);

				if let (Some(Prefix), (true, Suffix)) = (Prefix, Suffix) {
					Add(
						&mut Out,
						&format!("{Prefix}${Suffix}"),
						&Relative,
						None,
					);
				}

				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[1],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				let Kind = match Call.Name.contains("Notification") {
					true => Some("Notification"),

					false => {
						match Call.Name.contains("Request") {
							true => Some("Request"),

							false => None,
						}
					},
				};

				Add(&mut Out, &Method, &Relative, Kind);
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Helper) {
			if Call.Args.len() < 2 {
				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[1],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				let Kind = match Call.Name == "SendCocoonNotification"
					|| Call.Name == "SendDocumentMetadata"
				{
					true => Some("Notification"),

					false => Some("Request"),
				};

				Add(&mut Out, &Method, &Relative, Kind);
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Language) {
			if Call.Args.len() < 4 {
				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[3],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				Add(&mut Out, &Method, &Relative, Some("Request"));
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Resolve) {
			if Call.Args.len() < 3 {
				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[2],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				Add(&mut Out, &Method, &Relative, Some("Request"));
			}
		}

		if Relative.ends_with("FeatureMethods/InvokeProvider.rs") {
			for Each in Patterns.Invoke.captures_iter(&Text) {
				if let Some(Match) = Each.get(1) {
					Add(&mut Out, Match.as_str(), &Relative, None);
				}
			}
		}

		if Relative == "Environment/FileSystemProvider/Bridge.rs" {
			for Each in Patterns.Fs.find_iter(&Text) {
				let Method = Each.as_str().trim_matches('"');

				Add(&mut Out, Method, &Relative, None);
			}
		}

		for Each in Patterns.TreeView.captures_iter(&Text) {
			if let Some(Match) = Each.get(1) {
				Add(&mut Out, Match.as_str(), &Relative, None);
			}
		}
	}

	for Each in Out.Keys.values_mut() {
		Each.sort();

		Each.dedup();
	}

	Ok(Out)
}
