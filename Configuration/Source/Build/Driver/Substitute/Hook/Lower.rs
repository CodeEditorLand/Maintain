//! # Build::Driver::Substitute::Hook::Lower: the `lower` hook
//!
//! ## Contract
//!
//! - `Fn(Context:&Context) -> Result<Outcome, String>`: read
//!   `Target/Substitute/Contract.rs`, collect its `pub struct`, `pub trait`,
//!   trait `fn` and operation notes (`// operation ` or `/// operation `), and
//!   render `Target/Substitute/Provider.rs` as `quote!` tokens through
//!   `Hosted::Code::Pretty::Fn` under a provenance header.
//! - `MUST` recognize both `/// operation Type::Operation` (doc comments
//!   emitted by `Hook::Contract`) and the legacy `// operation` prefix.
//!
//! ## Limits
//!
//! - Reads the contract by line scanning, not by parsing it as Rust.

/// The `lower` hook: render the provider skeleton from the contract file
/// (`Target/Substitute/Contract.rs`) into `Target/Substitute/Provider.rs` -
/// one `impl` per contract struct with a `todo!()` method per operation - and
/// digest it.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Contract = Context.Root.join("Target/Substitute/Contract.rs");

	let Text = std::fs::read_to_string(&Contract).map_err(|Cause| {
		format!(
			"lower refused: contract file is absent: {}: {Cause}",
			Contract.display()
		)
	})?;

	let mut Types:Vec<String> = Vec::new();

	let mut Traits:Vec<(String, Vec<String>)> = Vec::new();

	let mut Operations:Vec<(String, String)> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.strip_prefix("pub struct ") {
			Some(Rest) => {
				let Name = Rest
					.split(|Each:char| Each == ' ' || Each == '{')
					.next()
					.unwrap_or("")
					.trim();

				if !Name.is_empty() && !Types.iter().any(|Each| Each == Name) {
					Types.push(Name.to_string());
				}
			},

			None => {},
		}

		match Trimmed.strip_prefix("pub trait ") {
			Some(Rest) => {
				let Name = Rest
					.split(|Each:char| Each == ' ' || Each == '{')
					.next()
					.unwrap_or("")
					.trim();

				if !Name.is_empty() {
					Traits.push((Name.to_string(), Vec::new()));
				}
			},

			None => {},
		}

		match Trimmed.strip_prefix("fn ") {
			Some(Rest) => {
				match Rest.split_once('(') {
					Some((Method, _)) => {
						let Method = Method.trim();

						match Traits.last_mut() {
							Some(Last) => {
								if !Method.is_empty()
									&& !Last.1.iter().any(|Each| Each == Method)
								{
									Last.1.push(Method.to_string());
								}
							},

							None => {},
						}
					},

					None => {},
				}
			},

			None => {},
		}

		let Operation = Trimmed
			.strip_prefix("/// operation ")
			.or_else(|| Trimmed.strip_prefix("// operation "));

		match Operation {
			Some(Rest) => {
				match Rest.split_once("::") {
					Some((Type_Name, Operation)) => {
						let Pair =
							(Type_Name.to_string(), Operation.to_string());

						if !Operations.contains(&Pair) {
							Operations.push(Pair);
						}
					},

					None => {},
				}
			},

			None => {},
		}
	}

	if Types.is_empty() && Traits.is_empty() {
		return Err(String::from(
			"lower refused: contract carries no pub struct or pub trait",
		));
	}

	let mut Header = Hosted::Text::Builder::Struct::New();

	Header.Line(&Hosted::Provenance::Line::Fn(Producer));

	Header.Line("// lower from contract");

	let mut Items:Vec<TokenStream> = Vec::new();

	for Name in &Types {
		let Type_Name = format_ident!("{}", Name);

		let mut Methods:Vec<TokenStream> = Vec::new();

		for (Owner, Operation) in &Operations {
			if Owner != Name {
				continue;
			}

			let Method = format_ident!("{}", Operation);

			let Message = format!("{Name}::{Operation}");

			Methods.push(quote! {
				pub fn #Method(&self) {
					todo!(#Message)
				}
			});
		}

		Items.push(quote! {
			impl #Type_Name {
				#(#Methods)*
			}
		});
	}

	for (Name, Method_Names) in &Traits {
		let Trait_Name = format_ident!("{}", Name);

		let Provider = format_ident!("{}Provider", Name);

		let mut Methods:Vec<TokenStream> = Vec::new();

		for Method_Name in Method_Names {
			let Method = format_ident!("{}", Method_Name);

			let Message = format!("{Name}::{Method_Name}");

			Methods.push(quote! {
				fn #Method(&self) {
					todo!(#Message)
				}
			});
		}

		Items.push(quote! {
			pub struct #Provider;

			impl #Trait_Name for #Provider {
				#(#Methods)*
			}
		});
	}

	let Tokens = quote! { #(#Items)* };

	let Out = Hosted::Code::Pretty::Fn(Tokens, &Header.Finish());

	let At = Context.Root.join("Target/Substitute/Provider.rs");

	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"lower refused: cannot create `{}`: {Cause}",
					Parent.display()
				)
			})?;
		},

		None => {},
	}

	std::fs::write(&At, &Out).map_err(|Cause| {
		format!("lower refused: cannot write `{}`: {Cause}", At.display())
	})?;

	let Digest = Projective::File::Digest_Of::Fn(&Out);

	Ok(Outcome {
		Command:String::from("Lower::Provider"),

		Digest,

		Gate:String::from("contract present"),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Lower;
use crate::Build::Driver::Substitute::Contract::Producer::Const as Producer;
use crate::Build::Driver::Substitute::Contract::Context::Struct as Context;
use crate::Build::Driver::Substitute::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Substitute::Render::Rust_Type::Fn as Rust_Type;
use crate::Build::Driver::Substitute::Render::Ident::Fn as Ident;
use crate::Build::Driver::Substitute::Render::Write_Contract::Fn as Write_Contract;
use crate::Build::Driver::Substitute::Contract::Modifiers::Const as Modifiers;
use crate::Build::Driver::Substitute::Render::Member_Name::Fn as Member_Name;
use crate::Build::Driver::Substitute::Render::Visible::Fn as Visible;
use crate::Build::Driver::Substitute::Hook::Contract::Fn as Contract;
use crate::Build::Driver::Substitute::Hook::Wire::Fn as Wire;
use crate::Build::Driver::Substitute::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Substitute::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Substitute::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Substitute::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Substitute::Pipeline::CLI::Fn as CLI;
