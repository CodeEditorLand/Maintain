//! # DeriveReverse::Reverse::Sender::Collect: Collect every reverse sender key in the Mountain source tree.
//!
//! ## Contract
//!
//! - `Fn`: Collect every reverse sender key in the Mountain source tree.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// Collect every reverse sender key in the Mountain source tree.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read and `Enum::Manifest`
/// when a scan pattern does not compile.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<Found> {

	let Root = LandRoot.join(Mountain);

	let Patterns = Patterns::Fn()?;

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out = Found { Keys:BBTreeMap::new(), Kinds:BBTreeMap::new() };

	for File in Files {
		let Raw = Hosted::Scan::File::Text(&File).map_err(RuntimeErrorEnum::IO)?;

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

				if let (Some(Prefix), (true, Suffix)) = (
					Prefix,

					Resolve_Method_Expr(
						&Call.Args[2],

						&Text,

						Call.Index,

						&Patterns,
					),
				) {
					Add(
						&mut Out,

						&format!("{Prefix}${Suffix}"),

						&Relative,

						None,
					);
				}

				continue;
			}

			if let (true, Method) =
				Resolve_Method_Expr(&Call.Args[1], &Text, Call.Index, &Patterns)

			{
				Add(
					&mut Out,

					&Method,

					&Relative,

					match Call.Name.contains("Notification") {
						true => Some("Notification"),

						false => {
							match Call.Name.contains("Request") {
								true => Some("Request"),

								false => None,
							}
						},
					},
				);
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Helper) {
			if Call.Args.len() < 2 {
				continue;
			}

			if let (true, Method) =
				Resolve_Method_Expr(&Call.Args[1], &Text, Call.Index, &Patterns)

			{
				Add(
					&mut Out,

					&Method,

					&Relative,

					match Call.Name == "SendCocoonNotification"
						|| Call.Name == "SendDocumentMetadata"
					{
						true => Some("Notification"),

						false => Some("Request"),
					},
				);
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Language) {
			if Call.Args.len() < 4 {
				continue;
			}

			if let (true, Method) =
				Resolve_Method_Expr(&Call.Args[3], &Text, Call.Index, &Patterns)

			{
				Add(&mut Out, &Method, &Relative, Some("Request"));
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Resolve) {
			if Call.Args.len() < 3 {
				continue;
			}

			if let (true, Method) =
				Resolve_Method_Expr(&Call.Args[2], &Text, Call.Index, &Patterns)

			{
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

		if Relative.contains("FileSystemProvider/Bridge") {
			for Each in Patterns.FS.find_iter(&Text) {
				Add(&mut Out, Each.as_str().trim_matches('"'), &Relative, None);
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use crate::Reverse::Sender::{
	Found::SenderFound as Found,
	Patterns::SenderPatterns as Patterns,
	Resolve::{
		Add::Fn as Add,
		Resolve_Method_Expr::Fn as Resolve_Method_Expr,
		Resolve_Prefix::Fn as Resolve_Prefix,
	},
	Scan::{
		Find_Calls::Fn as Find_Calls,
		Mountain::Const as Mountain,
		Relative::Fn as Relative,
		Strip_Comments::Fn as Strip_Comments,
		Walk::Fn as Walk,
	},
};
