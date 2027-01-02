//! # Derivation::ReactorDescriptors::Parse_Priority: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Parse_Priority` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Parse the `Priority` match into a variant → lane map and the wildcard
/// default lane.
pub(super) fn Fn(
	Source: &str,
) -> Result<(BBTreeMap<String, String>, String), String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("Priority.rs: {Why}"))?;

	let mut Lanes: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Default_Lane: Option<String> = None;

	for Item in &File.items {
		let syn::Item::Impl(Implementation) = Item else {
			continue;
		};

		for Each in &Implementation.items {
			let syn::ImplItem::Fn(Function) = Each else {
				continue;
			};

			if Function.sig.ident != "Priority" {
				continue;
			}

			let mut Found: Option<&syn::ExprMatch> = None;

			for Statement in &Function.block.stmts {
				if let syn::Stmt::Expr(syn::Expr::Match(Matched), _) = Statement
				{
					Found = Some(Matched);
				}
			}

			let Some(Matched) = Found else {
				continue;
			};

			for Arm in &Matched.arms {
				let Some(Lane) = Expr_Last_Ident(&Arm.body) else {
					continue;
				};

				let Names = Pattern_Names(&Arm.pat);

				if Names.is_empty() {
					Default_Lane = Some(Lane);
				} else {
					for Name in Names {
						Lanes.insert(Name, Lane.clone());
					}
				}
			}
		}
	}

	let Default_Lane = Default_Lane.ok_or_else(|| {
		String::from("Priority.rs: Priority match has no wildcard default arm")
	})?;

	Ok((Lanes, Default_Lane))
}


use super::Expr_Last_Ident::Fn as Expr_Last_Ident;
use super::Pattern_Names::Fn as Pattern_Names;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
