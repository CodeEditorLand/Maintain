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
pub(crate) fn Fn(Sheet:&Sheet, Params:&FormalParameters) -> Vec<Parameter> {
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

use oxc_ast::ast::FormalParameters;
use oxc_span::GetSpan;

use crate::Oracle::Module::Sheet::Struct as Sheet;
use crate::Oracle::Record::Parameter::Struct as Parameter;
use crate::Oracle::Support::PatternName::Fn as PatternName;
use crate::Oracle::Support::Slice::Fn as Slice;
