//! # ServiceGraph::ParseAccessorBagKeys: populated `__CEL_SERVICES__` keys
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: top-level keys of the object literal assigned
//!   to `globalThis.__CEL_SERVICES__ = { ... }`, read through the shared OXC
//!   boundary. Strings, template literals, comments and nested object members
//!   are not reported. Plain properties, shorthand properties and
//!   object-literal getters (`get Key() { ... }`) are reported; ordinary
//!   methods, setters and spread properties are skipped.
//!
//! ## Limits
//!
//! - Only a direct object-literal assignment is read; keys added later (for
//!   example `Object.assign`) are invisible.

/// Top-level keys of the object literal assigned to
/// `globalThis.__CEL_SERVICES__`.
pub fn Fn(Text:&str) -> Vec<String> {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		"CELExposeAccessor.ts",
	);

	let mut Collector = Collector {
		Keys:Vec::new(),

		Seen:std::collections::BTreeSet::new(),

		Marker:std::marker::PhantomData,
	};

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Keys
}

struct Collector<'a> {

	Keys:Vec<String>,

	Seen:std::collections::BTreeSet<String>,

	Marker:std::marker::PhantomData<&'a ()>,
}

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for Collector<'a> {

	fn visit_assignment_expression(
		&mut self,

		Node:&Syntactic::TypeScript::Oxc::Ast::ast::AssignmentExpression<'a>,
	) {
		if Node.operator
			== Syntactic::TypeScript::Oxc::Ast::ast::AssignmentOperator::Assign
		{
			if let Syntactic::TypeScript::Oxc::Ast::ast::AssignmentTarget::StaticMemberExpression(
				Member,
			) = &Node.left
			{
				if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Object) =
					&Member.object
				{
					if Object.name.as_str() == "globalThis"
						&& Member.property.name.as_str() == "__CEL_SERVICES__"
					{
						if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::ObjectExpression(
							Object,
						) = &Node.right
						{
							for Property in &Object.properties {
								let Key = match Property {
									Syntactic::TypeScript::Oxc::Ast::ast::ObjectPropertyKind::ObjectProperty(
										Property,
									) => Some(&Property.key),

									// OXC classifies `get Key() { ... }` as a
									// `MethodProperty` with `ObjectMethodKind::Get`.
									// A getter populates the bag key on first read
									// just like a plain property, so the ServiceGraph
									// population check must see it.
									Syntactic::TypeScript::Oxc::Ast::ast::ObjectPropertyKind::MethodProperty(
										Property,
									) if Property.kind
										== Syntactic::TypeScript::Oxc::Ast::ast::ObjectMethodKind::Get =>
									{
										Some(&Property.key)
									},

									_ => None,
								};

								if let Some(Key) = Key {
									if let Some(Name) = PropertyName(Key) {
										if self.Seen.insert(Name.clone()) {
											self.Keys.push(Name);
										}
									}
								}
							}
						}
					}
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_assignment_expression(
			self, Node,
		);
	}
}

fn PropertyName(
	Key:&Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey<'_>,
) -> Option<String> {

	match Key {
		Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticIdentifier(Ident) => {
			Some(Ident.name.to_string())
		},

		Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticStringLiteral(Text) => {
			Some(Text.value.as_str().unwrap_or_default().to_string())
		},

		Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StringLiteral(Text) => {
			Some(Text.value.as_str().unwrap_or_default().to_string())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Traverse::Visit;
