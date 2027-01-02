//! # ValidateModel::Parse::Rust::Handler::Cfg_Text: leaf

pub(in crate::Parse) fn Fn(Tokens: proc_macro2::TokenStream) -> (Option<String>, String) {
	let mut Feature: Option<String> = None;

	let mut Saw_Feature = false;

	let mut Inner_Text = String::new();

	for Token in Tokens {
		match &Token {
			proc_macro2::TokenTree::Group(Group) => {
				if Group.delimiter() == proc_macro2::Delimiter::Parenthesis {
					Inner_Text = Group.stream().to_string();
				}

				for Nested in Group.stream() {
					if let proc_macro2::TokenTree::Ident(Ident) = &Nested {
						if Ident.to_string() == "feature" {
							Saw_Feature = true;
						}
					}

					if Saw_Feature {
						if let proc_macro2::TokenTree::Literal(Literal) =
							&Nested
						{
							let Text = Literal.to_string();

							if Text.starts_with('"')
								&& Text.ends_with('"')
								&& Text.len() >= 2
							{
								Feature =
									Some(Text[1..Text.len() - 1].to_string());

								Saw_Feature = false;
							}
						}
					}
				}
			},

			_ => {},
		}
	}

	(Feature, Inner_Text.trim().to_string())
}
