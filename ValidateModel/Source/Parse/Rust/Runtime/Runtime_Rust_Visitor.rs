//! # ValidateModel::Parse::Rust::Runtime::Runtime_Rust_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Hits: Vec<Runtime_Rust_Hit>,

	/// Names bound by this file's own items or non-parser imports. A parser
	/// crate shares names with ordinary domain types (`Style` in the syntax
	/// highlighter), and a local binding shadows the extern crate name.
	pub(in crate::Parse) Local: BBTreeSet<String>,

	/// Value bindings (`let`, parameters, match arms, loops, closures) that
	/// shadow a single-segment path in expression position, such as
	/// `Style.Foreground` after `let Style = StyleOf(Scope)`. They do not
	/// shadow multi-segment type/module paths like `Style::From_Crate`.
	pub(in crate::Parse) Values: BBTreeSet<String>,
}

pub mod ImplVisit;

use bbtree::unsync::{BBTreeSet};

use crate::Parse::Rust::Runtime::Runtime_Rust_Hit::Struct as Runtime_Rust_Hit;
