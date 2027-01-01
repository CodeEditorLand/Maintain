//! # ServiceGraph::ParseFile: one OXC pass over a workbench module
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Parsed`: parse `Text` through the shared
//!   `Syntactic::TypeScript::Parse::File` boundary and collect, from the AST:
//!   named imports (`ImportSpecifier`), `const X = refineServiceDecorator(Y)`
//!   aliases, `registerSingleton(IX, Impl, mode)` calls (including `new
//!   SyncDescriptor` arguments and generic type arguments),
//!   `serviceCollection.set` / `services.set` / `collection.set` instance
//!   registrations and `registerInstance` calls.
//! - `MUST` read the TypeScript/JavaScript through OXC, never through a local
//!   regular expression or text slice for syntax.
//! - Raw expression text for `implementation` is sliced by AST span and
//!   trimmed, preserving the reported implementation strings.
//!
//! ## Limits
//!
//! - Does not type-check; re-exported or computed decorators are invisible.
//! - Type-only named imports are skipped, matching the authored-import form the
//!   graph resolves.
//! - A parse with diagnostics still visits the produced program; malformed
//!   syntax may yield a partial extraction.

/// Everything extracted from one module in a single OXC pass.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Parsed {

	pub Imports: BBTreeMap<String, crate::Model::ImportBinding>,

	pub Refined: BBTreeMap<String, String>,

	pub Calls: Vec<crate::Model::Call>,

	pub Sets: Vec<crate::Model::CollectionCall>,

	pub HasRegistrationMarkers: bool,
}

/// Parse one module and collect its imports, refined decorators and calls.
pub fn Fn(Text: &str, Path: &str) -> Parsed {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Result = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Path);

	let mut Collector = Collector {
		Text,

		Parsed: Parsed {
			HasRegistrationMarkers: Text.contains("registerSingleton")

				|| Text.contains(".set("),

			..Parsed::default()
		},

		Marker: std::marker::PhantomData,
	};

	Syntactic::TypeScript::Traverse::Fn(&Result.program, &mut Collector);

	Collector.Parsed
}

struct Collector<'t, 'a> {

	Text: &'t str,

	Parsed: Parsed,

	Marker: std::marker::PhantomData<&'a ()>,
}

impl<'t, 'a> Syntactic::TypeScript::Traverse::Visit<'a> for Collector<'t, 'a> {

	fn visit_import_declaration(
		&mut self,

		Node: &Syntactic::TypeScript::Oxc::Ast::ast::ImportDeclaration<'a>,
	) {
		if Node.import_kind
			== Syntactic::TypeScript::Oxc::Ast::ast::ImportOrExportKind::Value
		{
			let From =
				Node.source.value.as_str().unwrap_or_default().to_string();

			if let Some(Specifiers) = &Node.specifiers {
				for Specifier in Specifiers {
					if let Syntactic::TypeScript::Oxc::Ast::ast::ImportDeclarationSpecifier::ImportSpecifier(
						Specifier,
					) = Specifier
					{
						if Specifier.import_kind
							== Syntactic::TypeScript::Oxc::Ast::ast::ImportOrExportKind::Type
						{
							continue;
						}

						let Imported = ModuleName(&Specifier.imported);

						let Local = Specifier.local.name.to_string();

						if !Imported.is_empty() && !Local.is_empty() {
							self.Parsed.Imports.insert(
								Local,

								crate::Model::ImportBinding {
									imported:Imported,

									from:From.clone(),
								},
							);
						}
					}
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_import_declaration(
			self, Node,
		);
	}

	fn visit_variable_declaration(
		&mut self,

		Node: &Syntactic::TypeScript::Oxc::Ast::ast::VariableDeclaration<'a>,
	) {
		if Node.kind == Syntactic::TypeScript::Oxc::Ast::ast::VariableDeclarationKind::Const {
			for Declarator in &Node.declarations {
				if let Syntactic::TypeScript::Oxc::Ast::ast::BindingPattern::BindingIdentifier(Ident) =
					&Declarator.id
				{
					if let Some(Syntactic::TypeScript::Oxc::Ast::ast::Expression::CallExpression(
						Call,
					)) = &Declarator.init
					{
						if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Callee) =
							&Call.callee
						{
							if Callee.name.as_str() == "refineServiceDecorator"
							{
								if let Some(
									Syntactic::TypeScript::Oxc::Ast::ast::Argument::Identifier(Base),
								) = Call.arguments.first()

								{
									self.Parsed.Refined.insert(
										Ident.name.to_string(),

										Base.name.to_string(),
									);
								}
							}
						}
					}
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_variable_declaration(
			self, Node,
		);
	}

	fn visit_call_expression(
		&mut self,

		Node: &Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'a>,
	) {
		let CalleeName = match &Node.callee {
			Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Callee) => {
				Some(Callee.name.as_str())
			},

			Syntactic::TypeScript::Oxc::Ast::ast::Expression::StaticMemberExpression(Member) => {
				Some(Member.property.name.as_str())
			},

			_ => None,
		};

		if let Some("registerSingleton") = CalleeName {
			if let Some(Call) = RegisterSingleton(self.Text, Node) {
				self.Parsed.Calls.push(Call);
			}
		} else if let Some("registerInstance") = CalleeName {
			if Node.arguments.len() >= 2 {
				if let Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::Identifier(Ident)) =
					Node.arguments.first()

				{
					self.Parsed.Sets.push(
						crate::Model::CollectionCall {
							symbol:Ident.name.to_string(),

							implementation:String::from("(instance)"),
						},
					);
				}
			}
		} else if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::StaticMemberExpression(Member) =
			&Node.callee
		{
			if Member.property.name.as_str() == "set"
				&& IsCollection(&Member.object)

				&& Node.arguments.len() >= 2
			{
				if let Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::Identifier(Ident)) =
					Node.arguments.first()

				{
					let Raw = Slice(self.Text, Node.arguments[1].span());

					self.Parsed.Sets.push(
						crate::Model::CollectionCall {
							symbol:Ident.name.to_string(),

							implementation:{ let Eliminated: String = Raw.trim().chars().take(80).collect(); Eliminated },
						},
					);
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_call_expression(self, Node);
	}
}

fn RegisterSingleton(
	Text: &str,

	Node: &Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'_>,
) -> Option<crate::Model::Call> {

	if Node.arguments.len() < 2 {
		return None;
	}

	let Syntactic::TypeScript::Oxc::Ast::ast::Argument::Identifier(Symbol) =
		&Node.arguments[0]
	else {
		return None;
	};

	let Second = &Node.arguments[1];

	let (Implementation, Mode) =
		if let Syntactic::TypeScript::Oxc::Ast::ast::Argument::NewExpression(
			New,
		) = Second
		{
			if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Callee) = &New.callee {
				if Callee.name.as_str() == "SyncDescriptor" {
					let First = New
						.arguments
						.first()
						.map(|Each| Slice(Text, Each.span()).trim())
						.filter(|Each| !Each.is_empty())
						.unwrap_or("?");

					let Mode =
						match New.arguments.get(2) {
							Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::BooleanLiteral(
								Value,
							)) if Value.value => "Delayed",

							_ => "Eager",
						};

					(format!("SyncDescriptor({First})"), Mode.to_string())
				} else {
					(
						Slice(Text, Second.span()).trim().to_string(),

						ModeOf(Node.arguments.get(2)),
					)
				}
			} else {
				(
					Slice(Text, Second.span()).trim().to_string(),

					ModeOf(Node.arguments.get(2)),
				)
			}
		} else {
			(
				Slice(Text, Second.span()).trim().to_string(),

				ModeOf(Node.arguments.get(2)),
			)
		};

	Some(crate::Model::Call {
		symbol: Symbol.name.to_string(),

		implementation: Implementation,

		mode: Mode,
	})
}

fn ModeOf(
	Argument: Option<&Syntactic::TypeScript::Oxc::Ast::ast::Argument<'_>>,
) -> String {

	match Argument {
		Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::BooleanLiteral(Value)) => {
			match Value.value {
				true => String::from("Delayed"),

				false => String::from("Eager"),
			}
		},

		Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::StaticMemberExpression(Member)) => {
			if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Object) = &Member.object
			{
				if Object.name.as_str() == "InstantiationType" {
					return match Member.property.name.as_str() {
						"Eager" => String::from("Eager"),

						"Delayed" => String::from("Delayed"),

						"Sync" => String::from("Sync"),

						_ => String::from("Other"),
					};
				}
			}

			String::from("Other")
		},

		_ => String::from("Other"),
	}
}

fn IsCollection(
	Object: &Syntactic::TypeScript::Oxc::Ast::ast::Expression<'_>,
) -> bool {

	matches!(match Object {
		Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Ident) => {
			Some(Ident.name.as_str())
		},

		Syntactic::TypeScript::Oxc::Ast::ast::Expression::StaticMemberExpression(Member) => {
			Some(Member.property.name.as_str())
		},

		_ => None,
	}, Some("serviceCollection" | "services" | "collection"))
}

fn ModuleName(
	Name: &Syntactic::TypeScript::Oxc::Ast::ast::ModuleExportName<'_>,
) -> String {

	match Name {
		Syntactic::TypeScript::Oxc::Ast::ast::ModuleExportName::IdentifierName(Ident) => {
			Ident.name.to_string()
		},

		Syntactic::TypeScript::Oxc::Ast::ast::ModuleExportName::IdentifierReference(Ident) => {
			Ident.name.to_string()
		},

		Syntactic::TypeScript::Oxc::Ast::ast::ModuleExportName::StringLiteral(Text) => {
			Text.value.as_str().unwrap_or_default().to_string()
		},
	}
}

fn Slice<'a>(Text: &'a str, Span: Syntactic::TypeScript::Oxc::Span) -> &'a str {

	Text.get(Span.start as usize..Span.end as usize).unwrap_or("")
}

// Canonical ServiceGraphParsed Container kind (`Body = Parsed`).
Carrier::Define_Container_Kind!(
	ParsedKind,

	"ServiceGraphParsed",

	Parsed,

	Columns = ["Imports", "Refined", "Calls", "Sets", "HasRegistrationMarkers"]
);

/// Canonical Container row for one Parsed.
pub type ParsedContainer = Carrier::Row<ParsedKind>;

impl Parsed {

	/// Wraps this Parsed row as one canonical Container row.
	pub fn As_Container(&self) -> ParsedContainer {
		ParsedContainer::From_Body(
			format!("ServiceGraphParsed:{}", self.HasRegistrationMarkers),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::Oxc::GetSpan;

use Syntactic::TypeScript::Traverse::Visit;
