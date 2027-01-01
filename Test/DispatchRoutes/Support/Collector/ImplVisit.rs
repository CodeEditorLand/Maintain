//! # Test::DispatchRoutes::Support::Collector::ImplVisit: Visit one AST and collect paths and match-arm literal patterns.

impl<'ast> Visit<'ast> for super::SupportCollectorRow {

	fn visit_macro(&mut self, Node:&'ast Macro) {
		let Segments = &Node.path.segments;

		if Segments
			.last()
			.map(|Each| Each.ident == "Trigger" || Each.ident == "Lookup")
			.unwrap_or(false)

			&& Segments
				.first()
				.map(|Each| Each.ident == "Compositional")
				.unwrap_or(false)

		{
			self.Out.Macros += 1;

			WalkTokens(&Node.tokens, &mut self.Out);
		}

		visit::visit_macro(self, Node);
	}

	fn visit_path(&mut self, Node:&'ast Path) {
		if let Some(Name) = VocabularyConstant(Node) {
			*self.Out.Consts.entry(Name).or_insert(0) += 1;
		}

		visit::visit_path(self, Node);
	}
}

use syn::{
	Macro,
	Path,
	visit::{self, Visit},
};

use crate::Support::{
	VocabularyConstant::Fn as VocabularyConstant,
	WalkTokens::Fn as WalkTokens,
};
