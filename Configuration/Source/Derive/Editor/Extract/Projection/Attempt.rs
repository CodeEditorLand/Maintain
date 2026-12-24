//! # Derive::Editor::Extract::Projection::Attempt: Lower one member's parameters and body, or name why not.
//!
//! ## Contract
//!
//! - `Fn`: Lower one member's parameters and body, or name why not.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

/// Lower one member's parameters and body, or name why not.
pub(crate) fn Fn(
	Definition:&Pending<'_>,

	Realised:&BBTreeMap<String, String>,

	Field:&BBTreeMap<String, String>,

	KnownTypes:&[Type],

	Signature:&BBTreeMap<String, Vec<String>>,

	Owner:&str,
) -> (Vec<Parameter>, Option<Vec<Instruction>>, Option<String>, String) {
	let mut Known:BBTreeMap<String, BBTreeMap<String, String>> = KnownTypes
		.iter()
		.map(|Each| {
			let Field = Each
				.Field
				.iter()
				.map(|One| (One.Name.clone(), One.Type.clone()))
				.collect();

			(Each.Name.clone(), Field)
		})
		.collect();

	// The selected type's own fields come last, so a dependency that happens
	// to share its name cannot shadow the type being emitted.
	Known.insert(Owner.to_string(), Field.clone());

	let mut Scope = crate::Derive::Editor::Lower::Contract::Scope::Struct {
		Known,

		Local:BBTreeMap::new(),

		Operation:Realised.clone(),

		Owner:Owner.to_string(),

		Parameter:BBTreeMap::new(),

		Return:Definition.Return.clone(),

		Signature:Signature.clone(),
	};

	for Each in &Definition.Parameter {
		Scope.Parameter.insert(Each.Name.clone(), Each.Type.clone());
	}

	// Rust has no default arguments: the consumer emits the full-arity
	// function plus one companion that supplies every default at once. A
	// member with some but not all defaults has no representable call, so it
	// refuses here rather than failing the consumer's build later.
	let Any = Definition.Parameter.iter().any(|Each| Each.Default.is_some());

	let All = Definition.Parameter.iter().all(|Each| Each.Default.is_some());

	// A *parameter* type the consumer cannot spell refuses the member here, not
	// fails its build later. A *result* type is different: when the source
	// states none, the single returned expression states it, and reading that
	// is derivation rather than a guess.
	let Unspellable = Definition
		.Parameter
		.iter()
		.map(|Each| Each.Type.as_str())
		.find(|Each| matches!(*Each, "Any" | "Unknown" | "Unsupported"));

	let mut Refusal:Option<String> =
		match (Any && !All, Unspellable) {
			(true, _) => Some(
				"some but not all parameters have defaults: a partial default \
				 call is not representable"
					.to_string(),
			),

			(false, Some(Type)) => {
				Some(format!(
					"parameter `{Type}` has no native representation, so this \
				 member cannot be emitted"
				))
			},

			(false, None) => None,
		};

	let mut Parameter:Vec<Parameter> =
		Vec::with_capacity(Definition.Parameter.len());

	for Each in &Definition.Parameter {
		Parameter.push(Parameter {
			Default:match Each.Default {
				Some(Source) => {
					match crate::Derive::Editor::Lower::Statement::Value_::Fn(Source, &Scope) {
						Ok(Value) => {
							match Definition.Kind {
								crate::Derive::Editor::Project::Model::OperationKind::Enum::Static
									if ContainsThis(&Value) =>
								{
									Refusal = Some(format!(
										"parameter `{}` defaults to `this`, which \
									 a static operation has no receiver for",
										Each.Name
									));

									None
								},

								_ => Some(Value),
							}
						},

						Err(Why) => {
							Refusal = Some(format!(
								"parameter `{}` has a default outside the \
							 vocabulary: {}",
								Each.Name, Why.Reason
							));

							None
						},
					}
				},

				None => None,
			},

			Mutable:false,

			Name:Each.Name.clone(),

			Type:Each.Type.clone(),
		});
	}

	let Body = M!(Take_Some_Or(Definition.Body, Body, {
		return (
			Parameter,
			None,
			Some(
				Refusal.unwrap_or_else(|| "operation has no body".to_string()),
			),
			Definition.Return.clone(),
		);
	}));

	match Refusal {
		Some(Reason) => {
			(Parameter, None, Some(Reason), Definition.Return.clone())
		},

		None => {
			match crate::Derive::Editor::Lower::Statement::Block::Fn(&Body.statements, &Scope) {
				Ok(Instructions) => {
					// A parameter the body appends to or assigns is bound
					// `mut`; the consumer never sees the body, so this is the
					// only place it can be known.
					let mut Touched:BBTreeSet<String> = BBTreeSet::new();

					Mutated(&Instructions, &mut Touched);

					for Each in &mut Parameter {
						Each.Mutable = Touched.contains(&Each.Name);
					}

					let Declared = Definition.Return.clone();

					if !matches!(
						Declared.as_str(),
						"Any" | "Unknown" | "Unsupported"
					) {
						return (Parameter, Some(Instructions), None, Declared);
					}

					let mut Returned:Vec<Expression> = Vec::new();

					Inferred(&Instructions, &mut Returned);

					match Returned.as_slice() {
						// One return states the type; the source simply did
						// not repeat it.
						[Only] => {
							match Scope.TypeOf(Only) {
								Some(Type) => {
									(Parameter, Some(Instructions), None, Type)
								},

								None => {
									(
										Parameter,
										None,
										Some(format!(
											"the member declares no result \
											 type and its returned expression \
											 has no type this projection can \
											 name"
										)),
										Declared,
									)
								},
							}
						},

						// More than one return is a union, and a union the
						// source never wrote is not one this vocabulary will
						// invent.
						_ => {
							(
								Parameter,
								None,
								Some(format!(
									"the member declares no result type and \
									 its body returns {} expressions: the \
									 vocabulary will not invent a union",
									Returned.len()
								)),
								Declared,
							)
						},
					}
				},

				Err(Why) => {
					(
						Parameter,
						None,
						Some(Why.Reason),
						Definition.Return.clone(),
					)
				},
			}
		},
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Derive::Editor::Lower;
use crate::Derive::Editor::Parse;
use crate::Derive::Editor::Project::Contract::Diagnostic::Struct as Diagnostic;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Model::Field::Struct as Field;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Contract::GeneratorIdentity::Struct as GeneratorIdentity;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::Module::Struct as Module;
use crate::Derive::Editor::Project::Model::Operation::Struct as Operation;
use crate::Derive::Editor::Project::Model::OperationKind::Enum as OperationKind;
use crate::Derive::Editor::Project::Model::Parameter::Struct as Parameter;
use crate::Derive::Editor::Project::Contract::Projection::Struct as Projection;
use crate::Derive::Editor::Project::Model::Service::Struct as Service;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Editor::Project::Model::Variant::Struct as Variant;

use crate::Derive::Editor::Extract::Projection::Pending::Struct as Pending;

use crate::Derive::Editor::Extract::Projection::Mutated::Fn as Mutated;

use crate::Derive::Editor::Extract::Projection::Inferred::Fn as Inferred;

use crate::Derive::Editor::Extract::Projection::ContainsThis::Fn as ContainsThis;

use crate::Derive::Editor::Extract::Type::TypeOf::Fn as TypeOf;
