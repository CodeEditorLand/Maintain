//! # ServiceGraph::ParseAccessorResolves: distinct `Resolve()` decorators
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: distinct service decorator symbols passed to
//!   `Resolve(InstantiationService, IX)` (also with a trailing comma), in
//!   first-appearance order, read through the shared OXC boundary.
//!
//! ## Limits
//!
//! - Only the two-argument form with `InstantiationService` first is read.

/// Distinct service decorator symbols passed to `Resolve(InstantiationService,
/// IX)`.
pub fn Fn(Text:&str) -> Vec<String> {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		"CELExposeAccessor.ts",
	);

	let mut Collector = Collector {
		Symbols:Vec::new(),

		Seen:std::collections::BTreeSet::new(),

		Marker:std::marker::PhantomData,
	};

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Symbols
}

struct Collector<'a> {

	Symbols:Vec<String>,

	Seen:std::collections::BTreeSet<String>,

	Marker:std::marker::PhantomData<&'a ()>,
}

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for Collector<'a> {

	fn visit_call_expression(
		&mut self,

		Node:&Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'a>,
	) {
		if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(
			Callee,
		) = &Node.callee
		{
			if Callee.name.as_str() == "Resolve" && Node.arguments.len() == 2 {
				let First = matches!(
					&Node.arguments[0],

					Syntactic::TypeScript::Oxc::Ast::ast::Argument::Identifier(Ident)
						if Ident.name.as_str() == "InstantiationService"
				);

				if First {
					if let Syntactic::TypeScript::Oxc::Ast::ast::Argument::Identifier(Symbol) =
						&Node.arguments[1]
					{
						let Name = Symbol.name.to_string();

						if self.Seen.insert(Name.clone()) {
							self.Symbols.push(Name);
						}
					}
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_call_expression(self, Node);
	}
}

use Syntactic::TypeScript::Traverse::Visit;
