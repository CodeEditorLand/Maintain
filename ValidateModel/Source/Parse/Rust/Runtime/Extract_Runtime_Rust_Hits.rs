//! # ValidateModel::Parse::Rust::Runtime::Extract_Runtime_Rust_Hits: leaf

/// Find runtime Rust calls into parser crates, `Script::Bind(` and
/// `Rest::Transpile` with syn, one hit per line in pattern-priority order.
pub fn Fn(
	Source: &str,
) -> Result<Vec<Runtime_Rust_Hit>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("runtime source: {Error}"))?;

	let mut Bindings = Local_Binding_Visitor {
		Names: BBTreeSet::new(),

		Values: BBTreeSet::new(),
	};

	syn::visit::Visit::visit_file(&mut Bindings, &File);

	let mut Visitor = Runtime_Rust_Visitor {
		Hits: Vec::new(),

		Local: Bindings.Names,

		Values: Bindings.Values,
	};

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	let mut Hits = Visitor.Hits;

	Hits.sort_by_key(|Each| {
		let Priority = match Each.ID.as_str() {
			"Syntactic/Style/Eliminate/oxc/tsrs call" => 0,

			"Script::Bind call" => 1,

			_ => 2,
		};

		(Each.Line, Priority)
	});

	let mut Seen: BBTreeSet<usize> = BBTreeSet::new();

	Hits.retain(|Each| Seen.insert(Each.Line));

	Ok(Hits)
}

use bbtree::unsync::{BBTreeSet};

use crate::Parse::Rust::Runtime::Runtime_Rust_Hit::Struct as Runtime_Rust_Hit;
use crate::Parse::Rust::Runtime::Runtime_Rust_Visitor::Struct as Runtime_Rust_Visitor;
use crate::Parse::Rust::Runtime::Local_Binding_Visitor::Struct as Local_Binding_Visitor;
