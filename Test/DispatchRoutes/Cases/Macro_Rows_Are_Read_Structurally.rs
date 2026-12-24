//! # Test::DispatchRoutes::Cases::Macro_Rows_Are_Read_Structurally: Asserts a `Compositional::Trigger!` `Rows` group is read from its token stream even though the file has no `syn::ExprMatch` for its arms.

/// Asserts a `Compositional::Trigger!` `Rows` group is read from its token
/// stream even though the file has no `syn::ExprMatch` for its arms.
#[test]
fn Fn() {
	let Text = r#"
		fn Route() {
			Compositional::Trigger! {
				Match: command.as_str(),
				Rows: {
					"cocoon:notify" => Notify(),
					"cocoon:request" => Request(),
					"prefix:guard" if command.starts_with("ignored:") => Other(),
				},
			};
		}
	"#;

	let File = syn::parse_file(Text).expect("the fixture must parse");

	let mut Visitor = Collector { Out:Extracted::default() };

	Visitor.visit_file(&File);

	let Extracted = Visitor.Out;

	assert_eq!(Extracted.Macros, 1);

	let Literals:BTreeSet<String> =
		Extracted.Literals.iter().cloned().collect();

	assert!(Literals.contains("cocoon:notify"));

	assert!(Literals.contains("cocoon:request"));

	// Only the arm pattern is a wire; the guard's string is not an arm.
	assert!(!Literals.contains("ignored:"));
}

use std::collections::BTreeSet;

use syn::visit::Visit;

use crate::Support::Collector::Struct as Collector;
use crate::Support::Extracted::Struct as Extracted;
