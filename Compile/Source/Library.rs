//! # Compile: Maintain's own proc macro
//!
//! ## Contract
//!
//! - `Template(Input:TokenStream) -> TokenStream`: parses one string literal,
//!   resolves it against `CARGO_MANIFEST_DIR`, reads the TypeScript template,
//!   compiles it with Rest to validate it, and expands to the original
//!   TypeScript source as a string literal so the caller can substitute its
//!   `__<Name>__` parameters at run time.
//! - `Resolve::Fn` resolves and validates the source path; `Compile::Fn`
//!   compiles it with Rest.
//! - Refuses input that is not a string literal, a missing
//!   `CARGO_MANIFEST_DIR`, a missing source file, a tokio runtime build
//!   failure, a Rest compile failure, or a missing emitted `.js` with a
//!   `syn::Error` compile error (mechanism: `syn::Error::to_compile_error`).
//!
//! ## Limits
//!
//! - Hard-codes `esmodule` module format and excludes `node_modules` and
//!   `.d.ts`; it does not expose compile options.
//! - Does not guarantee cleanup of the temporary `MaintainCompile-<pid>-<stem>`
//!   directory when compilation fails.
//! - `Template` validates the template with Rest's transpile; the substituted
//!   output is validated by the generator's own TypeScript check.
//! - The `#[proc_macro]` entry point MUST stay in the crate root; only the
//!   private helpers live in child modules.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

mod Compile;

mod Resolve;

/// Compiles the TypeScript template at `Input` with Rest to validate it and
/// expands to the original TypeScript source as a string literal.
#[proc_macro]
pub fn Template(Input: TokenStream) -> TokenStream {
	let Literal = match syn::parse::<syn::LitStr>(Input) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let Source = match Resolve::Fn(&Literal) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let Text = match std::fs::read_to_string(&Source) {
		Ok(Item) => Item,

		Err(Error) => {
			return syn::Error::new(
				Literal.span(),
				format!(
					"Template source unreadable: {}: {}",
					Source.display(),
					Error
				),
			)
			.to_compile_error()
			.into();
		},
	};

	if let Err(Error) = Compile::Fn(&Source, &Literal) {
		return Error.to_compile_error().into();
	}

	let TextLiteral = proc_macro2::Literal::string(&Text);

	quote::quote! { #TextLiteral }.into()
}

use proc_macro::TokenStream;
