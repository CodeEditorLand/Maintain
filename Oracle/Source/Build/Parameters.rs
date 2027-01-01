//! # Oracle::Build::Parameters: every parameter of a callable
//!
//! ## Contract
//!
//! - `Fn(Sheet:&Sheet, Params:&FormalParameters) -> Vec<Parameter>`: every
//!   parameter of a callable, rest included.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// Every parameter of a callable, rest included.
pub fn Fn(Sheet:&Sheet, Params:&FormalParameters) -> Vec<Parameter> {

	let mut Out:Vec<Parameter> = Vec::new();

	for Each in &Params.items {
		Out.push(Parameter {
			Default:Each
				.initializer
				.as_ref()
				.map(|It| Slice(Sheet.Text, It.span()).to_string()),

			Name:PatternName(Sheet.Text, &Each.pattern),

			Optional:Each.optional,

			Rest:false,

			Type:Each.type_annotation.as_ref().map(|It| {
				Slice(Sheet.Text, It.type_annotation.span()).to_string()
			}),
		});
	}

	match &Params.rest {
		Some(It) => {
			Out.push(Parameter {
				Default:None,

				Name:Slice(Sheet.Text, It.rest.span()).to_string(),

				Optional:false,

				Rest:true,

				Type:It.type_annotation.as_ref().map(|Each| {
					Slice(Sheet.Text, Each.type_annotation.span()).to_string()
				}),
			});
		},

		None => {},
	}

	Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::FormalParameters;

use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Module::Sheet::ModuleSheet as Sheet,
	Record::Parameter::RecordParameter as Parameter,
	Support::{
		PatternName::Fn as PatternName,
		Slice::Fn as Slice,
	},
};
