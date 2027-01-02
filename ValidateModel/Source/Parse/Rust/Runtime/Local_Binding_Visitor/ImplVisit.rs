//! # ValidateModel::Parse::Rust::Runtime::Local_Binding_Visitor::ImplVisit: leaf

impl<'ast> syn::visit::Visit<'ast> for super::Struct {
	fn visit_item_struct(&mut self, Node: &'ast syn::ItemStruct) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_struct(self, Node);
	}

	fn visit_item_enum(&mut self, Node: &'ast syn::ItemEnum) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_enum(self, Node);
	}

	fn visit_item_union(&mut self, Node: &'ast syn::ItemUnion) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_union(self, Node);
	}

	fn visit_item_type(&mut self, Node: &'ast syn::ItemType) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_type(self, Node);
	}

	fn visit_item_trait(&mut self, Node: &'ast syn::ItemTrait) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_trait(self, Node);
	}

	fn visit_item_mod(&mut self, Node: &'ast syn::ItemMod) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_mod(self, Node);
	}

	fn visit_item_const(&mut self, Node: &'ast syn::ItemConst) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_const(self, Node);
	}

	fn visit_item_static(&mut self, Node: &'ast syn::ItemStatic) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_static(self, Node);
	}

	fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
		self.Names.insert(Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);
	}

	fn visit_item_use(&mut self, Node: &'ast syn::ItemUse) {
		Collect_Use_Bindings(&Node.tree, None, &mut self.Names);

		syn::visit::visit_item_use(self, Node);
	}

	fn visit_pat_ident(&mut self, Node: &'ast syn::PatIdent) {
		self.Values.insert(Node.ident.to_string());

		syn::visit::visit_pat_ident(self, Node);
	}
}

use crate::Parse::Rust::Runtime::Collect_Use_Bindings::Fn as Collect_Use_Bindings;
