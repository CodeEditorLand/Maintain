//! # ValidateModel::Parse::Rust::Handler::Parse_Handler_Tokens: leaf

pub(in crate::Parse) fn Fn(
	Tokens: proc_macro2::TokenStream,
) -> Vec<Generate_Entry> {
	let List: Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Entries: Vec<Generate_Entry> = Vec::new();

	let mut Pending_Cfg: Option<String> = None;

	let mut Path_Segments: Vec<String> = Vec::new();

	let mut Index = 0usize;

	let Flush = |Path_Segments: &mut Vec<String>,

	             Pending_Cfg: &mut Option<String>,

	             Entries: &mut Vec<Generate_Entry>| {
		if let Some(Last) = Path_Segments.pop() {
			Entries
				.push(Generate_Entry { Name: Last, Cfg: Pending_Cfg.take() });
		}

		Path_Segments.clear();
	};

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Punct(Punct) => {
				match Punct.as_char() {
					',' => {
						Flush(
							&mut Path_Segments,
							&mut Pending_Cfg,
							&mut Entries,
						);

						Index += 1;
					},

					':' => {
						Index += 1;
					},

					'#' => {
						if let Some(proc_macro2::TokenTree::Group(Group)) =
							List.get(Index + 1)
						{
							if Group.delimiter()
								== proc_macro2::Delimiter::Bracket
							{
								let (Feature, Raw) = Cfg_Text(Group.stream());

								Pending_Cfg = Some(match Feature {
									Some(Name) => format!("feature:{Name}"),

									None => Raw,
								});
							}
						}

						Index += 2;
					},

					_ => {
						Index += 1;
					},
				}
			},

			proc_macro2::TokenTree::Ident(Ident) => {
				Path_Segments.push(Ident.to_string());

				Index += 1;
			},

			_ => {
				Index += 1;
			},
		}
	}

	Flush(&mut Path_Segments, &mut Pending_Cfg, &mut Entries);

	Entries
}

use crate::Parse::Rust::Handler::Generate_Entry::Struct as Generate_Entry;
use crate::Parse::Rust::Handler::Cfg_Text::Fn as Cfg_Text;
