//! # Derive::Editor::Extract: one parsed module into the IR a consumer reads
//!
//! ## What this is
//!
//! The selection pass: find the named class, project its owned fields,
//! then lower every member in two passes - statics first, so that an
//! instance member that delegates to one knows whether the delegate was
//! actually realised - and record a reason for every member that was not.
//!
//! ## Why it exists
//!
//! Upstream editor primitives delegate almost everything: `Position`'s
//! instance methods are one-line forwards to its statics. A single pass
//! would have to either lower those forwards optimistically or refuse
//! them all. Two passes make the dependency explicit, so an instance
//! member is realised only when its target is, and the refusal names the
//! target that was missing.
//!
//! ## What it refuses
//!
//! - A missing type: a module without the selected class is an error, not an
//!   empty projection.
//! - A dropped member: every member either carries a body or carries the reason
//!   it has none.
//! - A silent type mapping: the `number` → `U32` decision and the interface →
//!   struct collapse are recorded in `Diagnostic::Note`.
//!
//! Implementation detail: `Attempt` is the one place a body is lowered,
//! and `TypeName` is the one place a TypeScript annotation is resolved.

use std::collections::BTreeSet;

use oxc_ast::ast;

use super::{
	Lower,
	Parse,
	Project::{
		Diagnostic,
		Field,
		Instruction,
		Module,
		Operation,
		OperationKind,
		Parameter,
		Projection,
		SourceIdentity,
		Type,
	},
};

/// What one extraction run is asked for.
pub struct Request<'a> {
	/// The exact source text that was read.
	pub Text:&'a str,

	/// The repository-relative path it was read from.
	pub Path:&'a str,

	/// The upstream revision it was read at.
	pub Revision:&'a str,

	/// The class to project.
	pub Type:&'a str,
}

/// Project one source module.
pub fn Fn(Request:&Request<'_>) -> Result<Projection, Vec<String>> {
	let Found =
		Parse::Fn(Request.Text, Request.Path, Extractor { Type:Request.Type })?;

	Ok(Projection {
		Schema:super::Project::SCHEMA.to_string(),

		Source:SourceIdentity {
			Path:Request.Path.to_string(),

			Revision:Request.Revision.to_string(),

			Fingerprint:Fingerprint(Request.Text),

			Bytes:Request.Text.len(),

			Language:"TypeScript".to_string(),
		},

		Module:Found.Module,

		Diagnostic:Found.Diagnostic,
	})
}

/// One member, collected before anything is lowered.
struct Pending<'a> {
	/// The member name, in upstream spelling.
	Name:String,

	/// Whether it is reached through the type or an instance.
	Kind:OperationKind,

	/// Its parameters.
	Parameter:Vec<Parameter>,

	/// Its projected return type.
	Return:String,

	/// Its body, still borrowed from the arena.
	Body:Option<&'a ast::FunctionBody<'a>>,
}

/// What one walk of the program produced.
struct Found {
	/// The selected types.
	Module:Module,

	/// What the walk could and could not do.
	Diagnostic:Diagnostic,
}

/// The selection pass.
struct Extractor<'a> {
	/// The class to project.
	Type:&'a str,
}

impl Parse::Visit<Found> for Extractor<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Class:Option<&ast::Class<'_>> = None;

		let mut Interface:BTreeSet<String> = BTreeSet::new();

		let mut Note:Vec<String> = Vec::new();

		for Each in &Program.body {
			match Each {
				ast::Statement::ExportNamedDeclaration(Export) => {
					match &Export.declaration {
						Some(ast::Declaration::ClassDeclaration(
							Declaration,
						)) => {
							let Name = match &Declaration.id {
								Some(Identifier) => {
									Identifier.name.as_str().to_string()
								},

								None => String::new(),
							};

							match Name == self.Type {
								true => {
									Class = Some(&**Declaration);
								},

								false => {
									Note.push(format!(
										"class `{Name}` is outside the \
										 selected scope and was not projected"
									))
								},
							}
						},

						Some(ast::Declaration::TSInterfaceDeclaration(
							Declaration,
						)) => {
							Interface.insert(
								Declaration.id.name.as_str().to_string(),
							);
						},

						_ => {},
					}
				},

				_ => {},
			}
		}

		let Declaration = match Class {
			Some(Each) => Each,

			None => {
				return Err(vec![format!(
					"no class named `{}` in the selected module",
					self.Type
				)]);
			},
		};

		for Each in &Interface {
			Note.push(format!(
				"interface `{Each}` is projected as the selected type `{}`: \
				 the consumer emits one owned struct, so the interface and \
				 the class collapse",
				self.Type
			));
		}

		Note.push(
			"TypeScript `number` is projected per position: as a field or a \
			 parameter it is `U32`, because the coordinates in the selected \
			 module are 1-based and non-negative; as an operation result it \
			 is `I32`, because a numeric result may be a signed difference. \
			 Both decisions are assumptions, and the consumer validates them"
				.to_string(),
		);

		let mut Fields:Vec<Field> = Vec::new();

		let mut Pending:Vec<Pending<'_>> = Vec::new();

		let mut Symbol = 0usize;

		for Each in &Declaration.body.body {
			match Each {
				ast::ClassElement::PropertyDefinition(Property) => {
					let Name = match &Property.key {
						ast::PropertyKey::StaticIdentifier(Identifier) => {
							Identifier.name.as_str().to_string()
						},

						_ => continue,
					};

					Symbol += 1;

					Fields.push(Field {
						Name,

						Type:TypeName(
							Property.type_annotation.as_deref(),
							self.Type,
							Site::Field,
						),
					});
				},

				ast::ClassElement::MethodDefinition(Method) => {
					let Name = match &Method.key {
						ast::PropertyKey::StaticIdentifier(Identifier) => {
							Identifier.name.as_str().to_string()
						},

						_ => continue,
					};

					Symbol += 1;

					match Method.kind {
						ast::MethodDefinitionKind::Constructor => {
							Note.push(format!(
								"`{Name}` is a constructor: struct \
								 construction belongs to the consumer, so it \
								 is not lowered"
							));

							continue;
						},

						_ => {},
					}

					let Function = &Method.value;

					let mut Parameters:Vec<Parameter> = Vec::new();

					for Each in &Function.params.items {
						let ParameterName = match &Each.pattern {
							ast::BindingPattern::BindingIdentifier(
								Identifier,
							) => Identifier.name.as_str().to_string(),

							_ => continue,
						};

						let Annotated = Each.type_annotation.as_deref();

						Parameters.push(Parameter {
							Name:ParameterName,

							Type:TypeName(
								Annotated,
								self.Type,
								Site::Parameter,
							),
						});
					}

					Pending.push(Pending {
						Name,

						Kind:match Method.r#static {
							true => OperationKind::Static,

							false => OperationKind::Instance,
						},

						Parameter:Parameters,

						Return:TypeName(
							Function.return_type.as_deref(),
							self.Type,
							Site::Return,
						),

						Body:Function.body.as_deref(),
					});
				},

				_ => {},
			}
		}

		let mut Slot:Vec<Option<Operation>> =
			(0..Pending.len()).map(|_| None).collect();

		let mut Realised:BTreeSet<String> = BTreeSet::new();

		// Pass one: every static member. A static that lowers becomes a call
		// target for pass two; one that does not is already accounted for.
		for (Index, Definition) in Pending.iter().enumerate() {
			match Definition.Kind {
				OperationKind::Static => {},

				OperationKind::Instance => continue,
			}

			let (Body, Unsupported) = Attempt(Definition, &Realised);

			match &Unsupported {
				None => {
					Realised.insert(Definition.Name.clone());
				},

				Some(Reason) => {
					Note.push(format!(
						"`{}` refused: {Reason}",
						Definition.Name
					));
				},
			}

			Slot[Index] = Some(Operation {
				Name:Definition.Name.clone(),

				Kind:Definition.Kind,

				Parameter:Definition.Parameter.clone(),

				Return:Definition.Return.clone(),

				Body,

				Unsupported,
			});
		}

		// Pass two: every instance member, now that the realised statics are
		// known, so a forward to an unrealised static is refused by name.
		for (Index, Definition) in Pending.iter().enumerate() {
			match Definition.Kind {
				OperationKind::Instance => {},

				OperationKind::Static => continue,
			}

			let (Body, Unsupported) = Attempt(Definition, &Realised);

			match &Unsupported {
				None => {},

				Some(Reason) => {
					Note.push(format!(
						"`{}` refused: {Reason}",
						Definition.Name
					));
				},
			}

			Slot[Index] = Some(Operation {
				Name:Definition.Name.clone(),

				Kind:Definition.Kind,

				Parameter:Definition.Parameter.clone(),

				Return:Definition.Return.clone(),

				Body,

				Unsupported,
			});
		}

		let Operations:Vec<Operation> = Slot.into_iter().flatten().collect();

		let Supported =
			Operations.iter().filter(|Each| Each.Unsupported.is_none()).count();

		let Unsupported = Operations.len() - Supported;

		Ok(Found {
			Module:Module {
				Type:vec![Type {
					Name:self.Type.to_string(),

					Field:Fields,

					Operation:Operations,
				}],
			},

			Diagnostic:Diagnostic { Symbol, Supported, Unsupported, Note },
		})
	}
}

/// Lower one member's body, or name why not.
fn Attempt(
	Definition:&Pending<'_>,

	Realised:&BTreeSet<String>,
) -> (Option<Vec<Instruction>>, Option<String>) {
	let Body = match Definition.Body {
		Some(Body) => Body,

		None => {
			return (None, Some("operation has no body".to_string()));
		},
	};

	let mut Parameter:BTreeSet<String> = BTreeSet::new();

	for Each in &Definition.Parameter {
		Parameter.insert(Each.Name.clone());
	}

	let Scope = Lower::Scope {
		Parameter,

		Operation:Realised.clone(),

		Local:BTreeSet::new(),
	};

	match Lower::Block(&Body.statements, &Scope) {
		Ok(Instructions) => (Some(Instructions), None),

		Err(Refusal) => (None, Some(Refusal.Reason)),
	}
}

/// Where a projected type sits, which is what decides its numeric domain.
#[derive(Clone, Copy)]
enum Site {
	/// A stored field.
	Field,

	/// An operation parameter.
	Parameter,

	/// An operation's result.
	Return,
}

/// The projected type one TypeScript annotation names.
fn TypeName(
	Annotated:Option<&ast::TSTypeAnnotation<'_>>,

	Selected:&str,

	Site:Site,
) -> String {
	let Annotated = match Annotated {
		Some(Each) => Each,

		None => {
			return "Any".to_string();
		},
	};

	match &Annotated.type_annotation {
		ast::TSType::TSNumberKeyword(_) => {
			match Site {
				Site::Field | Site::Parameter => "U32".to_string(),

				Site::Return => "I32".to_string(),
			}
		},

		ast::TSType::TSBooleanKeyword(_) => "Boolean".to_string(),

		ast::TSType::TSStringKeyword(_) => "String".to_string(),

		ast::TSType::TSVoidKeyword(_) => "Unit".to_string(),

		ast::TSType::TSUnknownKeyword(_) => "Unknown".to_string(),

		ast::TSType::TSAnyKeyword(_) => "Any".to_string(),

		ast::TSType::TSNullKeyword(_) => "Null".to_string(),

		ast::TSType::TSTypeReference(Reference) => {
			match &Reference.type_name {
				ast::TSTypeName::IdentifierReference(Identifier) => {
					let Name = Identifier.name.as_str();

					match Name == format!("I{Selected}") {
						true => Selected.to_string(),

						false => Name.to_string(),
					}
				},

				_ => "Unsupported".to_string(),
			}
		},

		_ => "Unsupported".to_string(),
	}
}

/// Hex SHA-256 of the exact bytes that were parsed.
fn Fingerprint(Text:&str) -> String {
	use sha2::{Digest, Sha256};

	let Bytes = Sha256::digest(Text.as_bytes());

	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Each in Bytes {
		Out.push_str(&format!("{Each:02x}"));
	}

	Out
}
