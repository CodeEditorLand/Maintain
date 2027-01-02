//! # Contract::Render::Invariants: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Invariants` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Computed structural invariants of the derivation.
pub fn Fn(Output: &Output) -> Vec<Hosted::Certificate::Invariant> {
	use Hosted::Certificate::Invariant;

	let Errors = Count(Output, "error");

	let Pass = Count(Output, "pass");

	let Contracts = Contract_Names(&Output.Types);

	let Types_Ok = Output.Schema == Output_Schema
		&& !Output.Types.is_empty()
		&& Output.Types.iter().all(|Each| {
			!Each.Name.is_empty()
				&& !Each.Contract.is_empty()
				&& (Each.Kind == "struct" || Each.Kind == "tuple")
		});

	vec![
		Invariant {
			ID: String::from("Schema"),

			Ok: Output.Schema == Output_Schema,

			Detail: Output.Schema.clone(),
		},
		Invariant {
			ID: String::from("Types"),

			Ok: Types_Ok,

			Detail: format!(
				"types={} contracts={}",
				Output.Types.len(),
				Contracts.len()
			),
		},
		Invariant {
			ID: String::from("Checks"),

			Ok: Errors == 0,

			Detail: format!(
				"pass={Pass} errors={Errors} warnings={}",
				Count(Output, "warning")
			),
		},
	]
}


use super::Contract_Names::Fn as Contract_Names;
use super::Count::Fn as Count;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
