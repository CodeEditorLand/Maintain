//! # Validate::Rust_Source: parser-backed Rust token rows for source ratchets
//!
//! ## Contract
//!
//! - `Token_Kind`: the lexical class of one source token: `Ident`, `String`,
//!   `Punct` or `Other`.
//! - `Token_Row`: one token row `{ Kind, Text, Line }`; `Line` is the 1-based
//!   source line carrying the token.
//! - `Tokenize(<Source>) -> Result<Vec<Token_Row>, String>`: parses one Rust
//!   source through the canonical `proc_macro2` token stream, flattens groups
//!   into explicit `(`, `)`, `{`, `}`, `[`, `]` tokens, decodes string literals
//!   to their value, and drops comments and `#[doc = ...]` attributes so prose
//!   and documentation never count as code.
//! - `Find_Sequence(<Tokens>, <Pattern>) -> Vec<usize>`: every 1-based line
//!   whose consecutive ident/punct tokens equal `Pattern`.
//! - `MUST NOT` read files or write anything; validators own walking and
//!   reporting.
//!
//! ## Limits
//!
//! - Tokens are lexical, not a syntax tree: ratchets match fixed token
//!   sequences, not type-resolved constructs.
//! - A source that fails to lex is returned as `Err`; callers report it rather
//!   than skipping a file silently.
//!
//! Because: every source ratchet consumes one parser-backed token vocabulary
//! instead of ad-hoc line scans, so comments, raw strings and doc attributes
//! cannot hide or fabricate a finding.

/// Lexical class of one Rust source token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token_Kind {
	/// An identifier or keyword.
	Ident,

	/// A string or byte-string literal, decoded to its value.
	String,

	/// One punctuation token or synthetic group delimiter.
	Punct,

	/// A numeric, char or other literal.
	Other,
}

/// One Rust source token with its 1-based line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token_Row {
	/// Lexical class of the token.
	pub Kind: Token_Kind,

	/// Token text: identifier/keyword, decoded string value, punctuation or
	/// literal spelling.
	pub Text: String,

	/// 1-based line carrying the token.
	pub Line: usize,
}

/// Parse one Rust source into flat token rows without comments or doc
/// attributes.
pub fn Tokenize(Source: &str) -> Result<Vec<Token_Row>, String> {
	let Stream: TokenStream =
		Source.parse().map_err(|Why| format!("lex error: {Why}"))?;

	let Trees: Vec<TokenTree> = Stream.into_iter().collect();

	let mut Out: Vec<Token_Row> = Vec::new();

	Flatten(&Trees, &mut Out);

	Ok(Out)
}

/// Every 1-based line whose consecutive ident/punct tokens equal `Pattern`.
pub fn Find_Sequence(Tokens: &[Token_Row], Pattern: &[&str]) -> Vec<usize> {
	let mut Lines: Vec<usize> = Vec::new();

	let Some(Last) = Tokens.len().checked_sub(Pattern.len()) else {
		return Lines;
	};

	if Pattern.is_empty() {
		return Lines;
	}

	for Start in 0..=Last {
		let Matched = Pattern.iter().enumerate().all(|(Offset, Expected)| {
			let Token = &Tokens[Start + Offset];

			matches!(Token.Kind, Token_Kind::Ident | Token_Kind::Punct)
				&& Token.Text == *Expected
		});

		if Matched {
			Lines.push(Tokens[Start].Line);
		}
	}

	Lines
}

fn Flatten(Trees: &[TokenTree], Out: &mut Vec<Token_Row>) {
	let mut Index = 0usize;

	while Index < Trees.len() {
		if let Some(Next) = Skip_Doc_Attribute(Trees, Index) {
			Index = Next;

			continue;
		}

		match &Trees[Index] {
			TokenTree::Punct(Each) => {
				Out.push(Token_Row {
					Kind: Token_Kind::Punct,

					Text: Each.as_char().to_string(),

					Line: Each.span().start().line,
				});
			},

			TokenTree::Ident(Each) => {
				Out.push(Token_Row {
					Kind: Token_Kind::Ident,

					Text: Each.to_string(),

					Line: Each.span().start().line,
				});
			},

			TokenTree::Literal(Each) => {
				Out.push(Literal_Token(Each));
			},

			TokenTree::Group(Group) => {
				let Line = Group.span().start().line;

				let (Open, Close) = match Group.delimiter() {
					Delimiter::Parenthesis => (Some("("), Some(")")),

					Delimiter::Brace => (Some("{"), Some("}")),

					Delimiter::Bracket => (Some("["), Some("]")),

					Delimiter::None => (None, None),
				};

				if let Some(Open) = Open {
					Out.push(Token_Row {
						Kind: Token_Kind::Punct,

						Text: String::from(Open),

						Line,
					});
				}

				let Inner: Vec<TokenTree> =
					Group.stream().into_iter().collect();

				Flatten(&Inner, Out);

				if let Some(Close) = Close {
					Out.push(Token_Row {
						Kind: Token_Kind::Punct,

						Text: String::from(Close),

						Line,
					});
				}
			},
		}

		Index += 1;
	}
}

/// Where to resume after a `#[doc = "..."]` or `#![doc = "..."]` attribute;
/// skipping outer and inner doc attributes keeps documentation prose out of
/// source ratchets.
fn Skip_Doc_Attribute(Trees: &[TokenTree], Index: usize) -> Option<usize> {
	let Some(TokenTree::Punct(Hash)) = Trees.get(Index) else {
		return None;
	};

	if Hash.as_char() != '#' {
		return None;
	}

	let mut Next = Index + 1;

	if matches!(Trees.get(Next), Some(TokenTree::Punct(Each)) if Each.as_char() == '!')
	{
		Next += 1;
	}

	let Some(TokenTree::Group(Group)) = Trees.get(Next) else {
		return None;
	};

	if Group.delimiter() != Delimiter::Bracket {
		return None;
	}

	match Group.stream().into_iter().next() {
		Some(TokenTree::Ident(Each)) if Each.to_string() == "doc" => {
			Some(Next + 1)
		},

		_ => None,
	}
}

/// One literal token row: string and byte-string literals decode to their
/// value; every other literal keeps its spelling.
fn Literal_Token(Each: &Literal) -> Token_Row {
	let Raw = Each.to_string();

	let Line = Each.span().start().line;

	let Looks_Like_String = Raw.starts_with('"')
		|| Raw.starts_with("r\"")
		|| Raw.starts_with("r#")
		|| Raw.starts_with("b\"")
		|| Raw.starts_with("br\"")
		|| Raw.starts_with("br#");

	if Looks_Like_String {
		match syn::parse_str::<syn::Expr>(&Raw) {
			Ok(syn::Expr::Lit(syn::ExprLit {
				lit: syn::Lit::Str(Value),
				..
			})) => {
				return Token_Row {
					Kind: Token_Kind::String,

					Text: Value.value(),

					Line,
				};
			},

			Ok(syn::Expr::Lit(syn::ExprLit {
				lit: syn::Lit::ByteStr(Value),
				..
			})) => {
				return Token_Row {
					Kind: Token_Kind::String,

					Text: String::from_utf8_lossy(&Value.value()).into_owned(),

					Line,
				};
			},

			_ => {},
		}
	}

	Token_Row { Kind: Token_Kind::Other, Text: Raw, Line }
}

use proc_macro2::{Delimiter, Literal, TokenStream, TokenTree};
