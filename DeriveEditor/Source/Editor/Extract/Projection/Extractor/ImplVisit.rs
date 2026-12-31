//! # DeriveEditor::Editor::Extract::Projection::Extractor::ImplVisit: `Parse::Visit<Found> for Extractor<'_>` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Found> for Extractor<'_>``: `Parse::Visit<Found> for
//!   Extractor<'_>` implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection::Extractor`; the parent
//!   module owns the shared contract.

impl crate::Editor::Parse::Visit::ParseVisit<Found> for ProjectionExtractor<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Class:Option<&ast::Class<'_>> = None;

		let mut Enum:Option<&ast::TSEnumDeclaration<'_>> = None;

		let mut Interface:BBTreeSet<String> = BBTreeSet::new();

		let mut Note:Vec<String> = Vec::new();

		// Classes and enums declared without an `export` keyword, and the
		// identifier an `export default Identifier;` names, so an out-of-line
		// default or named export still selects the declaration it exports.
		let mut LocalClass:BBTreeMap<String, &ast::Class<'_>> =
			BBTreeMap::new();

		let mut LocalEnum:BBTreeMap<String, &ast::TSEnumDeclaration<'_>> =
			BBTreeMap::new();

		let mut Default:Option<String> = None;

		for Each in &Program.body {
			match Each {
				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::ClassDeclaration(Declaration) => {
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

						ast::Declaration::TSInterfaceDeclaration(
							Declaration,
						) => {
							Interface.insert(
								Declaration.id.name.as_str().to_string(),
							);
						},

						ast::Declaration::TSEnumDeclaration(Declaration) => {
							match Declaration.id.name.as_str() == self.Type {
								true => ExpressionExpression = Some(&**Declaration),

								false => {
									Note.push(format!(
										"enum `{}` is outside the selected \
										 scope and was not projected",
										Declaration.id.name
									))
								},
							}
						},

						ast::Declaration::VariableDeclaration(Declaration) => {
							for Each in &Declaration.declarations {
								let Declared = M!(Take_Some_Or(
									Decorator(Each),
									Declared,
									continue
								));

								match Declared.Name == self.Type {
									true => {
										let Symbol = 1usize;

										return Ok(Found {
											Diagnostic:Diagnostic {
												Note,

												Supported:Symbol,

												Symbol,

												Unsupported:0,
											},

											Module:Module {
												Type:vec![Type {
													Name:self.Type.to_string(),

													Span:SpanOf(Each.span),

													Extends:None,

													Field:Vec::new(),

													Operation:Vec::new(),

													Fingerprint:
														Fingerprint::default(),

													Variant:Vec::new(),

													Service:Some(Declared),
												}],
											},
										});
									},

									false => {},
								}
							}
						},

						_ => {},
					}
				},

				ast::Statement::ClassDeclaration(Declaration) => {
					if let Some(Identifier) = &Declaration.id {
						LocalClass.insert(
							Identifier.name.as_str().to_string(),
							&**Declaration,
						);
					}
				},

				ast::Statement::TSEnumDeclaration(Declaration) => {
					LocalEnum.insert(
						Declaration.id.name.as_str().to_string(),
						&**Declaration,
					);
				},

				ast::Statement::ExportDefaultDeclaration(Export) => {
					match &Export.declaration {
						ast::ExportDefaultDeclarationKind::ClassDeclaration(
							Declaration,
						) => {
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

						ast::ExportDefaultDeclarationKind::Identifier(
							Identifier,
						) => {
							Default =
								Some(Identifier.name.as_str().to_string());
						},

						_ => {},
					}
				},

				ast::Statement::ExportNamedDeclaration(Export) => {
					for Specifier in &Export.specifiers {
						let Exported = match &Specifier.exported {
							ast::ModuleExportName::IdentifierName(
								Identifier,
							) => Identifier.name.as_str(),

							ast::ModuleExportName::IdentifierReference(
								Identifier,
							) => Identifier.name.as_str(),

							ast::ModuleExportName::StringLiteral(Literal) => {
								match Literal.value.as_str() {
									Some(It) => It,

									None => continue,
								}
							},
						};

						let Local = match &Specifier.local {
							ast::ModuleExportName::IdentifierName(
								Identifier,
							) => Identifier.name.as_str(),

							ast::ModuleExportName::IdentifierReference(
								Identifier,
							) => Identifier.name.as_str(),

							ast::ModuleExportName::StringLiteral(Literal) => {
								match Literal.value.as_str() {
									Some(It) => It,

									None => continue,
								}
							},
						};

						// `export { Name }` exports `Name`; `export { Name as
						// default }` exports `Name` as the default, so both
						// select the declaration `Name`.
						if Exported != self.Type
							&& !(Exported == "default" && Local == self.Type)
						{
							continue;
						}

						if let Some(Found) = LocalClass.get(Local) {
							Class = Some(*Found);
						}

						if let Some(Found) = LocalEnum.get(Local) {
							ExpressionExpression = Some(*Found);
						}
					}
				},

				_ => {},
			}
		}

		// A default export written out of line (`export default Name;`) selects
		// the locally declared class or enum it names.
		if Class.is_none() && ExpressionExpression.is_none() {
			if let Some(Name) = &Default {
				if Name.as_str() == self.Type {
					if let Some(Found) = LocalClass.get(Name.as_str()) {
						Class = Some(*Found);
					} else if let Some(Found) = LocalEnum.get(Name.as_str()) {
						ExpressionExpression = Some(*Found);
					}
				}
			}
		}

		let Declaration = M!(Take_Some_Or(Class, Each, {
			match ExpressionExpression {
				// An enum is projected as its variants and nothing else: it
				// has no fields, no operations and no construction. Its
				// numbering is kept exactly as the source states it,
				// because those numbers cross a wire.
				Some(Declaration) => {
					let mut Variant:Vec<Variant> = Vec::new();

					let mut Symbol = 0usize;

					for Each in &Declaration.body.members {
						let Name = match &Each.id {
							ast::TSEnumMemberName::Identifier(Identifier) => {
								Identifier.name.as_str().to_string()
							},

							ast::TSEnumMemberName::String(Text) => {
								M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
							},

							// A computed member name is not a name the
							// projection can spell, and an enum whose
							// variants cannot be named is not one it can
							// emit.
							_ => {
								return Err(vec![
									"an enum member with a computed name is \
									 outside the vocabulary"
										.to_string(),
								]);
							},
						};

						// A string enum states its value as text, and a
						// numeric one as a number. Both are kept exactly as
						// written: these values cross a wire.
						let (Value, Text) = match &Each.initializer {
							Some(ast::Expression::NumericLiteral(Number)) => {
								(Number.value as i64, None)
							},

							Some(ast::Expression::StringLiteral(Text)) => {
								(
									0,
									Some(
										M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default),
									),
								)
							},

							_ => {
								return Err(vec![format!(
									"variant `{Name}` has no literal \
									 initialiser: an enum whose values the \
									 source does not state is not projected"
								)]);
							},
						};

						Symbol += 1;

						Variant.push(Variant { Name, Value, Text });
					}

					return Ok(Found {
						Module:Module {
							Type:vec![Type {
								Name:self.Type.to_string(),

								Span:SpanOf(Declaration.span),

								Extends:None,

								Field:Vec::new(),

								Operation:Vec::new(),

								Fingerprint:Fingerprint::default(),

								Variant,

								Service:None,
							}],
						},

						Diagnostic:Diagnostic {
							Symbol,

							Supported:Symbol,

							Unsupported:0,

							Note,
						},
					});
				},

				None => {
					return Err(vec![format!(
						"no class or enum named `{}` in the selected module",
						self.Type
					)]);
				},
			}
		}));

		// 0.162 replaced `super_class` with `heritage`, a wrapper whose
		// `expression` is not optional.
		let Extends = match &Declaration.heritage {
			Some(Heritage) => {
				match &Heritage.expression {
					ast::Expression::Identifier(Identifier) => {
						Some(Identifier.name.as_str().to_string())
					},

					_ => None,
				}
			},

			None => None,
		};

		match &Extends {
			Some(Base) => {
				Note.push(format!(
					"`{}` extends `{Base}`: its fields are flattened into \
					 this type, base first; inherited operations are not \
					 projected",
					self.Type
				))
			},

			None => {},
		}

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
					// A static is a class-level value, not instance state. It
					// is not a field, and counting it makes the type's arity
					// larger than every constructor's - which then refuses each
					// construction of it by "field order is the only mapping
					// the vocabulary can prove".
					match Property.r#static {
						true => {
							Note.push(format!(
								"a static property is class state, not \
								 instance state: it is not a field of this \
								 type"
							));

							continue;
						},

						false => {},
					}

					Symbol += 1;

					Fields.push(Field {
						Inherited:false,

						Name:match &Property.key {
							ast::PropertyKey::StaticIdentifier(Identifier) => {
								Identifier.name.as_str().to_string()
							},

							_ => continue,
						},

						Type:TypeName(
							Property.type_annotation.as_deref(),
							self.Type,
							Site::Field,
							self.Known,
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
							// TypeScript's constructor parameter properties
							// declare fields: `constructor(public start:
							// number)` is both a field and an assignment. A
							// class whose whole state is parameter properties
							// otherwise projects with no fields at all, and
							// every construction of it refuses on arity.
							let mut Declared = 0usize;

							for Each in &Method.value.params.items {
								match Each.accessibility.is_some()
									|| Each.readonly
								{
									true => {},

									false => continue,
								}

								Symbol += 1;

								Declared += 1;

								Fields.push(Field {
									Inherited:false,

									Name:match &Each.pattern {
									ast::BindingPattern::BindingIdentifier(
										Identifier,
									) => Identifier.name.as_str().to_string(),

									_ => continue,
								},

									Type:TypeName(
										Each.type_annotation.as_deref(),

										self.Type,

										Site::Field,

										self.Known,
									),
								});
							}

							Note.push(format!(
								"`{Name}` is a constructor: its {Declared} \
								 parameter properties are the type's fields, \
								 and construction belongs to the consumer"
							));

							continue;
						},

						_ => {},
					}

					let Function = &Method.value;

					let mut Parameters:Vec<PendingParameter<'_>> = Vec::new();

					for Each in &Function.params.items {
						let ParameterName = match &Each.pattern {
							ast::BindingPattern::BindingIdentifier(
								Identifier,
							) => Identifier.name.as_str().to_string(),

							_ => continue,
						};

						let Annotated = Each.type_annotation.as_deref();

						Parameters.push(PendingParameter {
							Default:Each.initializer.as_deref(),

							Name:ParameterName,

							Type:TypeName(
								Annotated,
								self.Type,
								Site::Parameter,
								self.Known,
							),
						});
					}

					Pending.push(Pending {
						Body:Function.body.as_deref(),

						Kind:match Method.r#static {
							true => crate::Editor::Project::Model::OperationKind::ModelOperationKind::Static,

							false => crate::Editor::Project::Model::OperationKind::ModelOperationKind::Instance,
						},

						Name,

						Parameter:Parameters,

						Return:TypeName(
							Function.return_type.as_deref(),

							self.Type,

							Site::Return,

							self.Known,
						),

						Span:SpanOf(Method.span),

						TypeParameter:M!(Function
							.type_parameters
							.as_ref()
							.map(|Each| {
								Each.params
									.iter()
									.map(|One| {
										One.name.name.as_str().to_string()
									})
									.collect()
							})
							|> Default),
					});
				},

				_ => {},
			}
		}

		// A subclass carries its base's state. The native representation
		// flattens it rather than nesting: every inherited field becomes an own
		// field, base first, which is the order `super(..)` assigns them. The
		// struct then needs no base field and no delegation for field access,
		// and `Inherited` still lets a reader tell the two apart.
		match &Extends {
			Some(Base) => {
				match self.Known.iter().find(|Each| Each.Name == *Base) {
					Some(Found) => {
						let mut Inherited:Vec<Field> = Found
							.Field
							.iter()
							.map(|Each| {
								Field {
									Inherited:true,

									Name:Each.Name.clone(),

									Type:Each.Type.clone(),
								}
							})
							.collect();

						Inherited.append(&mut Fields);

						Fields = Inherited;
					},

					None => {},
				}
			},

			None => {},
		}

		let mut Slot:Vec<Option<Operation>> =
			(0..Pending.len()).map(|_| None).collect();

		// Every realised operation's result type, so a call can be typed.
		let mut Realised:BBTreeMap<String, String> = BBTreeMap::new();

		// Every operation's declared parameter types, so a call can be checked
		// and an argument promoted to `Some` when the callee expects an
		// optional value.
		let mut Signature:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

		for Each in &Pending {
			Signature.insert(
				Each.Name.clone(),
				Each.Parameter.iter().map(|One| One.Type.clone()).collect(),
			);
		}

		let Field:BBTreeMap<String, String> = Fields
			.iter()
			.map(|Each| (Each.Name.clone(), Each.Type.clone()))
			.collect();

		// Pass one: every static member. A static that lowers becomes a call
		// target for pass two; one that does not is already accounted for.
		for (Index, Definition) in Pending.iter().enumerate() {
			match Definition.Kind {
				crate::Editor::Project::Model::OperationKind::ModelOperationKind::Static => {},

				crate::Editor::Project::Model::OperationKind::ModelOperationKind::Instance => continue,
			}

			let (Parameter, Body, Unsupported, Return) = Attempt(
				Definition, &Realised, &Field, self.Known, &Signature,
				self.Type,
			);

			match &Unsupported {
				None => {
					Realised.insert(Definition.Name.clone(), Return.clone());
				},

				Some(Reason) => {
					Note.push(format!(
						"`{}` refused: {Reason}",
						Definition.Name
					));
				},
			}

			Slot[Index] = Some(Operation {
				Body,

				Delegate:None,

				Kind:Definition.Kind,

				Name:Definition.Name.clone(),

				Parameter,

				Return,

				Span:Definition.Span,

				TypeParameter:Definition.TypeParameter.clone(),

				Unsupported,
			});
		}

		// Pass two: every instance member, now that the realised statics are
		// known, so a forward to an unrealised static is refused by name.
		for (Index, Definition) in Pending.iter().enumerate() {
			match Definition.Kind {
				crate::Editor::Project::Model::OperationKind::ModelOperationKind::Instance => {},

				crate::Editor::Project::Model::OperationKind::ModelOperationKind::Static => continue,
			}

			let (Parameter, Body, Unsupported, Return) = Attempt(
				Definition, &Realised, &Field, self.Known, &Signature,
				self.Type,
			);

			match &Unsupported {
				None => {
					Realised.insert(Definition.Name.clone(), Return.clone());
				},

				Some(Reason) => {
					Note.push(format!(
						"`{}` refused: {Reason}",
						Definition.Name
					));
				},
			}

			Slot[Index] = Some(Operation {
				Body,

				Delegate:None,

				Kind:Definition.Kind,

				Name:Definition.Name.clone(),

				Parameter,

				Return,

				Span:Definition.Span,

				TypeParameter:Definition.TypeParameter.clone(),

				Unsupported,
			});
		}

		let mut Operations:Vec<Operation> =
			Slot.into_iter().flatten().collect();

		// An inherited instance operation is forwarded, not copied. Statics are
		// already free functions in the consumer's scope, so only instance
		// methods need a receiver-adapting wrapper; an operation the subclass
		// overrides keeps the subclass's own realisation.
		match &Extends {
			Some(Base) => {
				match self.Known.iter().find(|Each| Each.Name == *Base) {
					Some(Found) => {
						let Inherited:Vec<Operation> = Found
							.Operation
							.iter()
							.filter(|Each| {
								Each.Unsupported.is_none()
									&& matches!(
										Each.Kind,

										crate::Editor::Project::Model::OperationKind::ModelOperationKind::Instance
									)
									&& !Operations
										.iter()
										.any(|One| One.Name == Each.Name)
							})
							.map(|Each| {
								Operation {
									Body:None,

									Delegate:Some(Base.clone()),

									Kind:crate::Editor::Project::Model::OperationKind::ModelOperationKind::Instance,

									Name:Each.Name.clone(),

									Parameter:Each.Parameter.clone(),

									Return:Each.Return.clone(),

									Span:Each.Span,

									// The delegate forwards to the base's
									// own realisation, which carries its
									// own parameters; the forwarding
									// function declares none.
									TypeParameter:Vec::new(),

									Unsupported:None,
								}
							})
							.collect();

						Operations.extend(Inherited);
					},

					None => {},
				}
			},

			None => {},
		}

		let Supported =
			Operations.iter().filter(|Each| Each.Unsupported.is_none()).count();

		let Unsupported = Operations.len() - Supported;

		Ok(Found {
			Diagnostic:Diagnostic { Note, Supported, Symbol, Unsupported },

			Module:Module {
				Type:vec![Type {
					Name:self.Type.to_string(),

					Span:SpanOf(Declaration.span),

					Extends,

					Field:Fields,

					Operation:Operations,

					Fingerprint:Fingerprint::default(),

					Variant:Vec::new(),

					Service:None,
				}],
			},
		})
	}
}

use bbtree::unsync::{
	BBTreeMap,
	BBTreeSet,
};

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Extract::{
		Contract::{
			Found::ContractFound as Found,
			Site::ContractSite as Site,
		},
		Projection::{
			Attempt::Fn as Attempt,
			Extractor::ProjectionExtractor,
			Pending::ProjectionPending as Pending,
			PendingParameter::ProjectionPendingParameter as PendingParameter,
		},
		Type::{
			Decorator::Fn as Decorator,
			SpanOf::Fn as SpanOf,
			TypeName::Fn as TypeName,
		},
	},
	Parse,
	Project::{
		Contract::{
			Diagnostic::ContractDiagnostic as Diagnostic,
			Fingerprint::ContractFingerprint as Fingerprint,
			Module::ContractModule as Module,
			Projection::ContractProjection as Projection,
			Span::ContractSpan as Span,
		},
		Expression::Expression::ExpressionExpression,
		Model::{
			Field::ModelField as Field,
			Operation::ModelOperationRow as Operation,
			OperationKind::ModelOperationKind as OperationKind,
			Parameter::ModelParameter as Parameter,
			Service::ModelService as Service,
			Type::ProjectModelRow as Type,
			Variant::ModelVariant as Variant,
		},
	},
};
