//! # Derivation::ReactorDescriptors::Source_Scan: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Source_Scan` struct and its impl verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// Structural scan of one authored routing projection source.
#[derive(Default)]
pub(super) struct Struct {
	pub(super) Calls: Vec<String>,

	pub(super) Paths: Vec<String>,

	pub(super) Functions: Vec<String>,

	pub(super) Descriptor_Literals: usize,
}

impl<'ast> syn::visit::Visit<'ast> for Struct {
	fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
		self.Functions.push(Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);
	}

	fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
		if let syn::Expr::Path(Path) = &*Node.func {
			self.Calls.push(Path_Text(&Path.path));
		}

		syn::visit::visit_expr_call(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node: &'ast syn::ExprMethodCall) {
		self.Calls.push(Node.method.to_string());

		syn::visit::visit_expr_method_call(self, Node);
	}

	fn visit_path(&mut self, Node: &'ast syn::Path) {
		self.Paths.push(Path_Text(Node));

		syn::visit::visit_path(self, Node);
	}

	fn visit_expr_struct(&mut self, Node: &'ast syn::ExprStruct) {
		if Path_Last(&Path_Text(&Node.path)) == "Descriptor" {
			self.Descriptor_Literals += 1;
		}

		syn::visit::visit_expr_struct(self, Node);
	}
}


use super::Path_Text::Fn as Path_Text;
use super::Path_Last::Fn as Path_Last;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
