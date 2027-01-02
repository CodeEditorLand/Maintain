//! # ValidateModel::Parse::Rust::Fact::Collect_Table_Macro_Names: leaf

pub(in crate::Parse) fn Fn(
	Tokens: proc_macro2::TokenStream,

	Out: &mut Vec<String>,
) {
	let List: Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0usize;

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Ident(Ident)
				if Ident.to_string() == "Table" =>
			{
				if let Some(proc_macro2::TokenTree::Punct(Punct)) =
					List.get(Index + 1)
				{
					if Punct.as_char() == '!' {
						if let Some(proc_macro2::TokenTree::Group(Group)) =
							List.get(Index + 2)
						{
							if Group.delimiter()
								== proc_macro2::Delimiter::Parenthesis
							{
								if let Some(proc_macro2::TokenTree::Literal(
									Literal,
								)) = {
									let Eliminated: Vec<
										proc_macro2::TokenTree,
									> = Group.stream().into_iter().collect();

									Eliminated
								}
								.first()
								{
									let Text = Literal.to_string();

									if Text.starts_with('"')
										&& Text.ends_with('"')
										&& Text.len() >= 2
									{
										Out.push(
											Text[1..Text.len() - 1].to_string(),
										);
									}
								}
							}
						}
					}
				}

				Index += 1;
			},

			proc_macro2::TokenTree::Group(Group) => {
				Fn(Group.stream(), Out);

				Index += 1;
			},

			_ => {
				Index += 1;
			},
		}
	}
}
