//! # ValidateModel::Parse::Rust::Tauri::Tauri_Plugin_Visitor::ImplVisit: leaf

impl<'ast> syn::visit::Visit<'ast> for super::Struct {
	fn visit_path(&mut self, Node: &'ast syn::Path) {
		if let Some(First) = Node.segments.first() {
			if let Some(Rest) =
				First.ident.to_string().strip_prefix("tauri_plugin_")
			{
				self.Plugins
					.insert(format!("tauri-plugin-{}", Rest.replace('_', "-")));
			}
		}

		syn::visit::visit_path(self, Node);
	}
}
