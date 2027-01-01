//! # ServiceGraph::ParseStateConsumers: `State<T>` consumers in Rust source
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: every `State<'_, T>` / `State<T>` type
//!   annotation (nested generics such as `Arc<ApplicationState>` kept whole)
//!   followed by every `.state::<T>()` turbofish call with a simple `T`.
//!   Comments and doc attributes are ignored by `syn`.
//! - `MUST` parse the Rust through `syn::parse_file`, never through a local
//!   regular expression.
//!
//! ## Limits
//!
//! - `.state::<T>()` with a nested generic type (for example
//!   `.state::<Arc<Runtime>>()`) is skipped, preserving the retired scanner's
//!   simple-type extraction; a `State<...>` type annotation keeps nesting.
//! - Text that does not parse as Rust yields an empty list.

/// Parse `State<'_, T>` / `State<T>` parameters and `.state::<T>()` calls.
pub fn Fn(Text: &str) -> Vec<String> {

	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	let mut Collector = Collector {
		Source: crate::RustSource::ServiceGraphRustSource::New(Text),

		Types: Vec::new(),

		Calls: Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &File);

	let mut Out = Collector.Types;

	Out.extend(Collector.Calls);

	Out
}

struct Collector<'a> {

	Source: crate::RustSource::ServiceGraphRustSource<'a>,

	Types: Vec<String>,

	Calls: Vec<String>,
}

impl<'ast, 'a> syn::visit::Visit<'ast> for Collector<'a> {

	fn visit_type_path(&mut self, Node: &'ast syn::TypePath) {
		if let Some(Last) = Node.path.segments.last() {
			if Last.ident == "State" {
				if let syn::PathArguments::AngleBracketed(_) = &Last.arguments {
					let Raw = self.Source.Slice(Node.span());

					if let Some(Type) = ExtractStateInner(Raw) {
						self.Types.push(Type);
					}
				}
			}
		}

		syn::visit::visit_type_path(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node: &'ast syn::ExprMethodCall) {
		if Node.method == "state" && Node.args.is_empty() {
			if let Some(Turbo) = &Node.turbofish {
				if let Some(First) = Turbo.args.first() {
					let Type =
						self.Source.Slice(First.span()).trim().to_string();

					if !Type.is_empty() && !Type.contains('>') {
						self.Calls.push(Type);
					}
				}
			}
		}

		syn::visit::visit_expr_method_call(self, Node);
	}
}

fn ExtractStateInner(Raw: &str) -> Option<String> {

	let Open = Raw.find('<')?;

	let Close = Raw.rfind('>')?;

	if Close <= Open {
		return None;
	}

	let Inner = Raw[Open + 1..Close].trim();

	let mut Parts: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Nested = 0i32;

	for Character in Inner.chars() {
		match Character {
			'<' => {
				Nested += 1;

				Current.push(Character);
			},

			'>' => {
				Nested -= 1;

				Current.push(Character);
			},

			',' if Nested == 0 => {
				Parts.push(Current.clone());

				Current.clear();
			},

			_ => Current.push(Character),
		}
	}

	Parts.push(Current);

	let First = Parts[0].trim().to_string();

	let Type = if First.starts_with('\'') {
		Parts[1..].join(",").trim().to_string()
	} else {
		Inner.to_string()
	};

	match Type.is_empty() {
		true => None,

		false => Some(Type),
	}
}

use syn::spanned::Spanned;
