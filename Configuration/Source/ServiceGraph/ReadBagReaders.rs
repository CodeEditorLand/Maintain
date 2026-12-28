//! # ServiceGraph::ReadBagReaders: shell sources that read `__CEL_SERVICES__`
//!
//! ## Contract
//!
//! - `Fn(Root, Directories) -> BTreeMap<String, BTreeSet<String>>`: key ->
//!   repo-relative files for `__CEL_SERVICES__?.Key`, `__CEL_SERVICES__.Key`
//!   and `__CEL_SERVICES__["Key"]` member reads, parsed through the shared OXC
//!   boundary.
//! - `MUST` skip comments and strings, so a key named only in documentation is
//!   not a read.
//!
//! ## Limits
//!
//! - Only `.ts`, `.tsx`, `.js` and `.mjs` files are parsed; `.astro` sources
//!   are not TypeScript/JavaScript.

/// Keys read from `__CEL_SERVICES__` by shell sources.
pub fn Fn(
	Root:&std::path::Path,

	Directories:&[String],
) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {

	let mut Readers:std::collections::BTreeMap<
		String,

		std::collections::BTreeSet<String>,

	> = std::collections::BTreeMap::new();

	for Directory in Directories {
		let Files = crate::ServiceGraph::WalkFiles::Fn(
			&Root.join(Directory),

			&crate::ServiceGraph::Constants::BagReaderExtensions,
		);

		for File in Files {
			let Ok(Text) = std::fs::read_to_string(&File) else {
				continue;
			};

			if !Text.contains("__CEL_SERVICES__") {
				continue;
			}

			let Relative =
				Hosted::Path::Relative::Fn(Root, &File).unwrap_or_default();

			for Key in Keys(&Text, &File.to_string_lossy()) {
				Readers.entry(Key).or_default().insert(Relative.clone());
			}
		}
	}

	Readers
}

fn Keys(Text:&str, Path:&str) -> Vec<String> {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Path);

	let mut Collector =
		Collector { Keys:Vec::new(), Marker:std::marker::PhantomData };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Keys
}

struct Collector<'a> {

	Keys:Vec<String>,

	Marker:std::marker::PhantomData<&'a ()>,
}

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for Collector<'a> {

	fn visit_static_member_expression(
		&mut self,

		Node:&Syntactic::TypeScript::Oxc::Ast::ast::StaticMemberExpression<'a>,
	) {
		if IsServicesObject(&Node.object) {
			let Key = Node.property.name.to_string();

			if !self.Keys.contains(&Key) {
				self.Keys.push(Key);
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_static_member_expression(
			self, Node,
		);
	}

	fn visit_computed_member_expression(
		&mut self,

		Node:&Syntactic::TypeScript::Oxc::Ast::ast::ComputedMemberExpression<
			'a,

		>,
	) {
		if IsServicesObject(&Node.object) {
			if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::StringLiteral(Text) =
				&Node.expression
			{
				if let Some(Key) = Text.value.as_str() {
					let Key = Key.to_string();

					if !self.Keys.contains(&Key) {
						self.Keys.push(Key);
					}
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_computed_member_expression(
			self, Node,
		);
	}
}

fn IsServicesObject(
	Object:&Syntactic::TypeScript::Oxc::Ast::ast::Expression<'_>,
) -> bool {

	match Object {
		Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Ident) => {
			Ident.name.as_str() == "__CEL_SERVICES__"
		},

		Syntactic::TypeScript::Oxc::Ast::ast::Expression::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "__CEL_SERVICES__"
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Traverse::Visit;
