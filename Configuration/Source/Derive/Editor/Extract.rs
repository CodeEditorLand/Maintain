//! # Derive::Editor::Extract: one parsed module into the IR a consumer reads
//!
//! ## Contract
//!
//! - `Fn(Request) -> Result<Projection, Vec<String>>`: parses one module and
//!   projects the selected exported class, enum or `createDecorator` service
//!   binding into the owned `Projection`.
//! - `Import(Text, Path) -> Result<Vec<Import>, Vec<String>>`: returns the
//!   named imports of one module.
//! - `Has(Text, Path, Type) -> Result<bool, Vec<String>>`: reports whether one
//!   module declares an exported class with the given name.
//! - `MUST` lower statics before instances so an instance forward sees which
//!   statics were realised; a forward to an unrealised static refuses the
//!   member (mechanism: two passes and `Lower::Scope::Operation`).
//! - `MUST` give every class member either a body or an `Unsupported` reason
//!   (mechanism: one `Operation` per member in `Slot`).
//! - `MUST` flatten inherited fields base-first and emit inherited instance
//!   operations as `Delegate` forwarders (mechanism: `Extends`/`Known`).
//! - `MUST` record the `number` domain decision and interface-to-struct
//!   collapse in `Diagnostic::Note` (mechanism: `Note` pushes).
//! - Refuses a module without the selected class or enum with `Err` (mechanism:
//!   `Result` and `match`).
//! - Refuses a partial default, an unspellable parameter type, a static default
//!   reading `this`, and an undeclared multi-return union as `Unsupported` on
//!   that member (mechanism: `Attempt`).
//!
//! ## Limits
//!
//! - Does not project a class that is not exported: only `export` declarations
//!   are read for classes, enums and services.
//! - Does not project inherited operations' bodies: an inherited instance
//!   operation is a forwarder with `Body:None` and `Delegate:Some(Base)`.
//! - Does not resolve a named or generic type annotation; it returns the name
//!   as written, and an unknown annotation becomes `Unsupported`.
//! - Does not map a constructor body: constructor parameter properties become
//!   fields and construction belongs to the consumer.
//! - Leaves `SourceIdentity::Dependency` empty.
//!
//! Cohesive mechanism: `Request`, `Fn`, `Import` and `Has` share one selection
//! and type-resolution vocabulary; the private `Extractor`, `Pending`,
//! `PendingParameter`, `Found`, `Attempt`, `TypeName`, `TypeOf`, `Collapse`,
//! `Union_`, `Decorator`, `Site`, `Imports`, `Probe`, `SpanOf`, `Mutated`,
//! `Inferred`, `ContainsThis` and `Fingerprint` helpers serve only those
//! entries, and splitting them would duplicate the type rules.

use std::collections::BTreeSet;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use oxc_ast::ast;

use super::{
	Lower,
	Parse,
	Project::{
		Diagnostic,
		Expression,
		Field,
		Fingerprint,
		GeneratorIdentity,
		Instruction,
		Module,
		Operation,
		OperationKind,
		Parameter,
		Projection,
		Service,
		SourceIdentity,
		Span,
		Type,
		Variant,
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

	/// The types another module already contributed.
	///
	/// A dependency's field list is as real as the selected type's: `Range`
	/// constructs a `Position`, and the arity of that construction is only
	/// checkable if the projection already knows what a `Position` holds.
	pub Known:&'a [Type],
}

/// Project one source module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or the selected class, enum or
/// service is absent, and when an enum has a computed member name or a
/// non-literal initialiser.
pub fn Fn(Request:&Request<'_>) -> Result<Projection, Vec<String>> {
	let Found = Parse::Fn(
		Request.Text,
		Request.Path,
		Extractor { Known:Request.Known, Type:Request.Type },
	)?;

	Ok(Projection {
		Diagnostic:Found.Diagnostic,

		Generator:GeneratorIdentity::Current(),

		Module:Found.Module,

		Schema:super::Project::Schema.to_string(),

		Source:SourceIdentity {
			Bytes:Request.Text.len(),

			Dependency:Vec::new(),

			Fingerprint:Fingerprint(Request.Text),

			Language:"TypeScript".to_string(),

			Path:Request.Path.to_string(),

			Revision:Request.Revision.to_string(),
		},
	})
}

/// One parameter, collected before its default is lowered.
struct PendingParameter<'a> {
	/// The parameter name, in upstream spelling.
	Name:String,

	/// Its projected type.
	Type:String,

	/// Its default, still borrowed from the arena.
	Default:Option<&'a ast::Expression<'a>>,
}

/// One member, collected before anything is lowered.
struct Pending<'a> {
	/// The member name, in upstream spelling.
	Name:String,

	/// Where the member sits in its source.
	Span:Span,

	/// Whether it is reached through the type or an instance.
	Kind:OperationKind,

	/// Its parameters.
	Parameter:Vec<PendingParameter<'a>>,

	/// Its projected return type.
	Return:String,

	/// Its type parameters, in source order.
	///
	/// The source states them and states no bounds, so the consumer emits them
	/// and invents nothing. A parameter named here is a name the consumer may
	/// spell as a Rust generic.
	TypeParameter:Vec<String>,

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

	/// The types another module already contributed.
	Known:&'a [Type],
}

impl Parse::Visit<Found> for Extractor<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Class:Option<&ast::Class<'_>> = None;

		let mut Enum:Option<&ast::TSEnumDeclaration<'_>> = None;

		let mut Interface:BBTreeSet<String> = BBTreeSet::new();

		let mut Note:Vec<String> = Vec::new();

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
								true => Enum = Some(&**Declaration),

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

				_ => {},
			}
		}

		let Declaration = M!(Take_Some_Or(Class, Each, {
			match Enum {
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

					let Name = match &Property.key {
						ast::PropertyKey::StaticIdentifier(Identifier) => {
							Identifier.name.as_str().to_string()
						},

						_ => continue,
					};

					Symbol += 1;

					Fields.push(Field {
						Inherited:false,

						Name,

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

								let ParameterName = match &Each.pattern {
									ast::BindingPattern::BindingIdentifier(
										Identifier,
									) => Identifier.name.as_str().to_string(),

									_ => continue,
								};

								Symbol += 1;

								Declared += 1;

								Fields.push(Field {
									Inherited:false,

									Name:ParameterName,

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
							true => OperationKind::Static,

							false => OperationKind::Instance,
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
				OperationKind::Static => {},

				OperationKind::Instance => continue,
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
				OperationKind::Instance => {},

				OperationKind::Static => continue,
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
										OperationKind::Instance
									)
									&& !Operations
										.iter()
										.any(|One| One.Name == Each.Name)
							})
							.map(|Each| {
								Operation {
									Body:None,

									Delegate:Some(Base.clone()),

									Kind:OperationKind::Instance,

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

/// Lower one member's parameters and body, or name why not.
fn Attempt(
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

	let mut Scope = Lower::Scope {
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

	let mut Refusal:Option<String> = match (Any && !All, Unspellable) {
		(true, _) => {
			Some(
				"some but not all parameters have defaults: a partial default \
				 call is not representable"
					.to_string(),
			)
		},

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
		let Default = match Each.Default {
			Some(Source) => {
				match Lower::Value_(Source, &Scope) {
					Ok(Value) => {
						match Definition.Kind {
							OperationKind::Static if ContainsThis(&Value) => {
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
		};

		Parameter.push(Parameter {
			Default,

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
			match Lower::Block(&Body.statements, &Scope) {
				Ok(Instructions) => {
					// A parameter the body appends to or assigns is bound
					// `mut`; the consumer never sees the body, so this is the
					// only place it can be known.
					let mut Touched:BTreeSet<String> = BTreeSet::new();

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

/// Collect every name the body appends to or assigns.
///
/// Used only to decide which parameters need a `mut` binding. The consumer
/// never sees the body, and a parameter that is never written must not be
/// declared mutable - a warning the source does not earn.
fn Mutated(Instructions:&[Instruction], Into:&mut BTreeSet<String>) {
	for Each in Instructions {
		match Each {
			Instruction::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			Instruction::Push { Target, .. } => {
				match Target {
					Expression::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			Instruction::If { Then, Otherwise, .. } => {
				Mutated(Then, Into);

				Mutated(Otherwise, Into);
			},

			Instruction::While { Body, .. } => Mutated(Body, Into),

			_ => {},
		}
	}
}

/// Collect every returned expression, descending into both arms and loops.
///
/// Used only to infer a result type the source did not state: one return states
/// the type, and more than one is a union the vocabulary will not invent.
fn Inferred(Instructions:&[Instruction], Into:&mut Vec<Expression>) {
	for Each in Instructions {
		match Each {
			Instruction::Return { Value } => Into.push(Value.clone()),

			Instruction::If { Then, Otherwise, .. } => {
				Inferred(Then, Into);

				Inferred(Otherwise, Into);
			},

			Instruction::While { Body, .. } => Inferred(Body, Into),

			_ => {},
		}
	}
}

/// Whether one lowered expression reads the receiver.
fn ContainsThis(Value:&Expression) -> bool {
	match Value {
		Expression::This => true,

		Expression::Member { Target, .. } => ContainsThis(Target),

		Expression::Arithmetic { Left, Right, .. }
		| Expression::Compare { Left, Right, .. }
		| Expression::Logic { Left, Right, .. }
		| Expression::Concat { Left, Right } => {
			ContainsThis(Left) || ContainsThis(Right)
		},

		Expression::Record { Field } => {
			Field.iter().any(|Each| ContainsThis(&Each.Value))
		},

		Expression::Local { .. }
		| Expression::Boolean { .. }
		| Expression::Number { .. }
		| Expression::Null
		| Expression::Text { .. } => false,

		Expression::Int32Coerce { Value } => ContainsThis(Value),

		Expression::Not { Value }
		| Expression::IsNone { Value }
		| Expression::Some { Value } => ContainsThis(Value),

		Expression::Narrowed { Value, .. } => ContainsThis(Value),

		Expression::Length { Target } => ContainsThis(Target),

		Expression::Invoke { Callee, Argument } => {
			ContainsThis(Callee) || Argument.iter().any(ContainsThis)
		},

		// A closure captures its receiver lexically, so a body that reads
		// `this` makes the value holding the closure a receiver read too.
		Expression::Lambda { Body, .. } => ContainsThis(Body),

		Expression::Call { Argument, .. }
		| Expression::Method { Argument, .. }
		| Expression::Intrinsic { Argument, .. }
		| Expression::Construct { Argument, .. } => Argument.iter().any(ContainsThis),
	}
}

/// One named import from another module.
pub struct Import {
	/// The specifier as written, e.g. `./position`.
	pub From:String,

	/// The imported name, e.g. `Position`.
	pub Name:String,
}

/// The named imports of one module.
///
/// Only named imports are reported: a default or namespace import names no
/// type this producer could project, and guessing that the module's single
/// class is the default export would be exactly the kind of assumption the
/// refusal table exists to avoid.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn`.
pub fn Import(Text:&str, Path:&str) -> Result<Vec<Import>, Vec<String>> {
	Parse::Fn(Text, Path, Imports)
}

/// The import scan.
struct Imports;

impl Parse::Visit<Vec<Import>> for Imports {
	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<Vec<Import>, Vec<String>> {
		let mut Out:Vec<Import> = Vec::new();

		for Each in &Program.body {
			let Declaration = match Each {
				ast::Statement::ImportDeclaration(Declaration) => Declaration,

				_ => continue,
			};

			let From = M!(Declaration
				.source
				.value
				.as_str()
				|> Map(|Each| Each.to_string())
				|> Default);

			let Specifiers =
				M!(Take_Some_Or(&Declaration.specifiers, Specifiers, continue));

			for Each in Specifiers {
				let Specifier = match Each {
					ast::ImportDeclarationSpecifier::ImportSpecifier(
						Specifier,
					) => Specifier,

					_ => continue,
				};

				let Name = match &Specifier.imported {
					ast::ModuleExportName::IdentifierName(Identifier) => {
						Identifier.name.as_str()
					},

					ast::ModuleExportName::IdentifierReference(Identifier) => {
						Identifier.name.as_str()
					},

					ast::ModuleExportName::StringLiteral(Literal) => {
						M!(Literal.value.as_str() |> Default)
					},
				};

				Out.push(Import { From:From.clone(), Name:Name.to_string() });
			}
		}

		Ok(Out)
	}
}

/// Whether one module declares a class with this name.
///
/// An import may name an interface, a constant or a function. Only a class can
/// be projected, and this answers that question without making a failed
/// projection look like a broken module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn`.
pub fn Has(Text:&str, Path:&str, Type:&str) -> Result<bool, Vec<String>> {
	Parse::Fn(Text, Path, Probe { Type })
}

/// The declaration probe.
struct Probe<'a> {
	/// The class name to look for.
	Type:&'a str,
}

impl Parse::Visit<bool> for Probe<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<bool, Vec<String>> {
		for Each in &Program.body {
			let Export = match Each {
				ast::Statement::ExportDeclaration(Export) => Export,

				_ => continue,
			};

			let Declaration = match &Export.declaration {
				ast::Declaration::ClassDeclaration(Declaration) => Declaration,

				_ => continue,
			};

			match &Declaration.id {
				Some(Identifier) if Identifier.name.as_str() == self.Type => {
					return Ok(true);
				},

				_ => {},
			}
		}

		Ok(false)
	}
}

/// One byte range, in the projection's own spelling.
fn SpanOf(Each:oxc_span::Span) -> Span {
	Span { End:Each.end, Start:Each.start }
}

/// The service one exported binding declares, when it declares one.
///
/// `export const ICommandService =
/// createDecorator<ICommandService>('commandService')` is three facts at once:
/// a name, a contract and an identity. All three are kept, because the identity
/// is the value the dependency graph looks up and the contract is the only
/// thing that says what the service offers.
///
/// Anything that is not that exact shape returns nothing rather than a partial
/// service: a binding that merely mentions `createDecorator` is not one.
fn Decorator(Each:&ast::VariableDeclarator<'_>) -> Option<Service> {
	let Name = match &Each.id {
		ast::BindingPattern::BindingIdentifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => return None,
	};

	let Call = match &Each.init {
		Some(ast::Expression::CallExpression(Call)) => Call,

		_ => return None,
	};

	match &Call.callee {
		ast::Expression::Identifier(Identifier)
			if Identifier.name.as_str() == "createDecorator" => {},

		_ => return None,
	}

	let Contract =
		match Call.type_arguments.as_ref().and_then(|Each| Each.params.first())
		{
			Some(ast::TSType::TSTypeReference(Reference)) => {
				match &Reference.type_name {
					ast::TSTypeName::IdentifierReference(Identifier) => {
						Identifier.name.as_str().to_string()
					},

					_ => return None,
				}
			},

			_ => return None,
		};

	let Identity = match Call.arguments.first() {
		Some(ast::Argument::StringLiteral(Text)) => {
			M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
		},

		_ => return None,
	};

	Some(Service { Contract, Identity, Name })
}

/// The carried type one reference name denotes, applying the interface
/// collapse.
///
/// `IPosition` names `Position` because the interface and the class project to
/// one owned struct. The rule holds for a dependency's interface too: `Range`
/// declares `IPosition` parameters without owning the type.
fn Collapse(Name:&str, Selected:&str, Known:&[Type]) -> String {
	let Bare = Name.strip_prefix('I').unwrap_or(Name);

	let Carried =
		Bare == Selected || Known.iter().any(|Each| Each.Name == Bare);

	match Carried && Bare.len() < Name.len() {
		true => Bare.to_string(),

		false => Name.to_string(),
	}
}

/// A union of one carried type and `null`/`undefined` is an optional value.
///
/// Any other union - two records, a string literal set, an intersection - is
/// outside the vocabulary and refuses rather than becoming a guess.
fn Union_(Union:&ast::TSUnionType<'_>, Selected:&str, Known:&[Type]) -> String {
	let mut Inner:Option<&ast::TSType<'_>> = None;

	let mut Absent = false;

	for Each in Union.types.iter() {
		match Each {
			ast::TSType::TSNullKeyword(_)
			| ast::TSType::TSUndefinedKeyword(_) => Absent = true,

			Other => {
				if Inner.is_some() {
					return "Unsupported".to_string();
				}

				Inner = Some(Other);
			},
		}
	}

	let Inner = match Inner {
		Some(ast::TSType::TSTypeReference(Reference)) => {
			match &Reference.type_name {
				ast::TSTypeName::IdentifierReference(Identifier) => {
					Collapse(Identifier.name.as_str(), Selected, Known)
				},

				_ => return "Unsupported".to_string(),
			}
		},

		_ => return "Unsupported".to_string(),
	};

	match Absent {
		true => format!("Option:{Inner}"),

		false => "Unsupported".to_string(),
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

	Known:&[Type],
) -> String {
	let Annotated = M!(Take_Some_Or(Annotated, Each, return "Any".to_string()));

	TypeOf(&Annotated.type_annotation, Selected, Site, Known)
}

/// The projected name of one type expression.
///
/// Separate from `TypeName` so a container can recurse into its element: `T[]`
/// is a `Vec<T>`, and the element goes through exactly the same rules as a bare
/// `T` would.
fn TypeOf(
	Annotated:&ast::TSType<'_>,

	Selected:&str,

	Site:Site,

	Known:&[Type],
) -> String {
	match Annotated {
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

		// An array is an ordered, growable sequence on both sides. The element
		// goes through the same rules, so `Position[]` becomes `Vec<Position>`
		// and `number[]` becomes `Vec<U32>`.
		ast::TSType::TSArrayType(Array) => {
			format!(
				"Vec<{}>",
				TypeOf(&Array.element_type, Selected, Site, Known)
			)
		},

		// A callback is a value, not a signature. `Box<dyn Fn(..) -> ..>` is
		// the representation that covers storing it in a field, returning it
		// and calling it later - all of which TypeScript allows - where a bare
		// `impl Fn` would reject them. The cost is one allocation, which is the
		// price of not narrowing the contract.
		ast::TSType::TSFunctionType(Function) => {
			let Argument:Vec<String> = Function
				.params
				.items
				.iter()
				.map(|Each| {
					TypeName(
						Each.type_annotation.as_deref(),
						Selected,
						Site::Parameter,
						Known,
					)
				})
				.collect();

			let Return = TypeOf(
				&Function.return_type.type_annotation,
				Selected,
				Site::Return,
				Known,
			);

			format!("Fn~{}~{}", Argument.join(","), Return)
		},

		// `readonly T[]` restricts mutation; it does not name a different type.
		// The operator is dropped and the inner type decides, because what the
		// type *is* and what may be done to it are separate questions - and
		// only the first one is being answered here.
		ast::TSType::TSTypeOperatorType(Operator) => {
			TypeOf(&Operator.type_annotation, Selected, Site, Known)
		},

		ast::TSType::TSUnionType(Union) => Union_(Union, Selected, Known),

		ast::TSType::TSTypeReference(Reference) => {
			match &Reference.type_name {
				ast::TSTypeName::IdentifierReference(Identifier) => {
					Collapse(Identifier.name.as_str(), Selected, Known)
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
