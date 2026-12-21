//! # Derive::Discard::Extract: every intentional null acknowledgement in one module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Record::Struct>, Vec<String>>`:
//!   parses the Rust source and returns one record per
//!   `Discard::Ack(Reason::New("..."))` call site, with the literal reason and
//!   the file it was written in, sorted by (File, Reason) and deduplicated.
//! - `MUST` recognise the acknowledgement by its syntax (`syn::Expr::Call`
//!   with a path ending in `Discard::Ack` or `Ack`, whose single argument is a
//!   `Reason::New` call with a string literal first argument), never by a
//!   regex (mechanism: `syn::visit::Visit`).
//! - `MUST` also read call sites inside macro token streams
//!   (`Compositional::Trigger!` rows and `macro_rules!` bodies) because `syn`
//!   does not parse macro DSL bodies as expressions (mechanism: recursive
//!   `proc_macro2::TokenTree` scan).
//! - `MUST` return a deterministic result independent of source order
//!   (mechanism: sort by `File` then `Reason`, then `dedup`).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Recognises only the `Ack(Reason::New("..."))` spelling. A reason built
//!   from a constant, a `format!`, or `Ack_With` yields no row.
//! - Token-scans macro bodies by identifier and literal position, not by
//!   parsing the macro grammar, so a macro that reorders the path segments or
//!   computes the reason text is missed.
//! - Does not prove a handler returns `null` at runtime; a syntactic call site
//!   is the evidence it records.
//!
//! Cohesive mechanism: `Fn`, the `Collector` visitor and the token scanner are
//! one selection pass over the parsed file and its macro token streams.

use super::Project::Record;

/// Read every intentional null acknowledgement in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Record::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let mut Collector = Collector { File:Path.to_string(), Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Collector.Found.sort_by(|Left, Right| {
		Left.File
			.cmp(&Right.File)
			.then_with(|| Left.Reason.cmp(&Right.Reason))
	});

	Collector.Found.dedup();

	Ok(Collector.Found)
}

/// The one selection pass over the parsed file.
struct Collector {
	/// The repository-relative file the call sites were read from.
	File:String,

	/// The acknowledgements found, in source order.
	Found:Vec<Record::Struct>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
	/// Record one `Discard::Ack(Reason::New("..."))` call expression.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		if let Some(Reason) = Reason_Of(Node) {
			self.Found.push(Record::Struct { Reason, File:self.File.clone() });
		}

		syn::visit::visit_expr_call(self, Node);
	}

	/// Descend into an expression-position macro's token stream.
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		Scan_Tokens(&Node.mac.tokens, &self.File, &mut self.Found);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		Scan_Tokens(&Node.mac.tokens, &self.File, &mut self.Found);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		Scan_Tokens(&Node.mac.tokens, &self.File, &mut self.Found);

		syn::visit::visit_item_macro(self, Node);
	}
}

/// The reason literal when one call is a `Discard::Ack(Reason::New("..."))`.
fn Reason_Of(Node:&syn::ExprCall) -> Option<String> {
	let Func = match &*Node.func {
		syn::Expr::Path(Value) => &Value.path,

		_ => return None,
	};

	let Ack = Path_Ends(Func, &["Discard", "Ack"]) || Path_Ends(Func, &["Ack"]);

	if !Ack || Node.args.len() != 1 {
		return None;
	}

	let Argument = match Node.args.first()? {
		syn::Expr::Call(Value) => Value,

		_ => return None,
	};

	let Reason = match &*Argument.func {
		syn::Expr::Path(Value) => &Value.path,

		_ => return None,
	};

	if !Path_Ends(Reason, &["Reason", "New"]) {
		return None;
	}

	match Argument.args.first()? {
		syn::Expr::Lit(Value) => match &Value.lit {
			syn::Lit::Str(Text) => Some(Text.value()),

			_ => None,
		},

		_ => None,
	}
}

/// Whether one path ends with the given segment tail.
fn Path_Ends(Path:&syn::Path, Tail:&[&str]) -> bool {
	let Count = Path.segments.len();

	if Count < Tail.len() {
		return false;
	}

	Path.segments
		.iter()
		.skip(Count - Tail.len())
		.zip(Tail.iter())
		.all(|(Segment, Name)| Segment.ident.to_string() == *Name)
}

/// Walk one macro token stream for acknowledgement calls.
fn Scan_Tokens(
	Tokens:&proc_macro2::TokenStream,

	File:&str,

	Found:&mut Vec<Record::Struct>,
) {
	let List:Vec<proc_macro2::TokenTree> = Tokens.clone().into_iter().collect();

	let mut Index = 0;

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Ident(Value)
				if Value.to_string() == "Ack" =>
			{
				if let Some(proc_macro2::TokenTree::Group(Group)) =
					List.get(Index + 1)
				{
					Scan_Ack(Group.stream(), File, Found);
				}
			},

			proc_macro2::TokenTree::Group(Group) => {
				Scan_Tokens(&Group.stream(), File, Found);
			},

			_ => {},
		}

		Index += 1;
	}
}

/// Walk the argument group of one `Ack` call for a `Reason::New` literal.
fn Scan_Ack(
	Tokens:proc_macro2::TokenStream,

	File:&str,

	Found:&mut Vec<Record::Struct>,
) {
	let List:Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0;

	while Index < List.len() {
		if let proc_macro2::TokenTree::Ident(Value) = &List[Index] {
			if Value.to_string() == "New" {
				if let Some(proc_macro2::TokenTree::Group(Group)) =
					List.get(Index + 1)
				{
					if let Some(Reason) = First_Literal(Group.stream()) {
						Found.push(Record::Struct {
							Reason,

							File:File.to_string(),
						});
					}
				}
			}
		}

		if let proc_macro2::TokenTree::Group(Group) = &List[Index] {
			Scan_Ack(Group.stream(), File, Found);
		}

		Index += 1;
	}
}

/// The first string literal in one token stream.
fn First_Literal(Tokens:proc_macro2::TokenStream) -> Option<String> {
	for Tree in Tokens {
		if let proc_macro2::TokenTree::Literal(Value) = Tree {
			let Stream =
				proc_macro2::TokenStream::from(proc_macro2::TokenTree::Literal(
					Value,
				));

			if let Ok(Text) = syn::parse2::<syn::LitStr>(Stream) {
				return Some(Text.value());
			}
		}
	}

	None
}
