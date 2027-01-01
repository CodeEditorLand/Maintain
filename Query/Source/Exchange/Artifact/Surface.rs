//! # Query::Exchange::Artifact::Surface: the public surface of generated Rust

/// The public surface of generated Rust. Syntactic only, never a qualification.
pub(in crate::Exchange) fn Fn(Text:&str) -> ErrorResultType<Vec<String>> {

	let File = syn::parse_file(Text).map_err(Error)?;

	let mut Out:Vec<String> = Vec::new();

	for Item in File.items {
		match Item {
			syn::Item::Struct(It) => {
				match matches!(It.vis, syn::Visibility::Public(_)) {
					true => {
						Out.push(format!("struct {}", It.ident));

						for Field in It.fields {
							match matches!(
								Field.vis,

								syn::Visibility::Public(_)
							) {
								true => {
									Out.push(format!(
										"{}::{}: {}",

										It.ident,

										M!(Field
											.ident
											.map(|Each| Each.to_string())
											|> Default),

										Field.ty.to_token_stream()
									));
								},

								false => {},
							}
						}
					},

					false => {},
				}
			},

			syn::Item::Enum(It) => {
				match matches!(It.vis, syn::Visibility::Public(_)) {
					true => {
						Out.push(format!("enum {}", It.ident));

						for Variant in It.variants {
							Out.push(format!(
								"{}::{}",

								It.ident,

								Variant.to_token_stream()
							));
						}
					},

					false => {},
				}
			},

			syn::Item::Fn(It) => {
				match matches!(It.vis, syn::Visibility::Public(_)) {
					true => {
						Out.push(It.sig.to_token_stream().to_string());
					},

					false => {},
				}
			},

			syn::Item::Impl(It) => {
				match It.trait_.is_none() {
					true => {
						let Owner = It.self_ty.to_token_stream().to_string();

						for Member in It.items {
							match Member {
								syn::ImplItem::Fn(Inner) => {
									match matches!(
										Inner.vis,

										syn::Visibility::Public(_)
									) {
										true => {
											Out.push(format!(
												"{}::{}",

												Owner,

												Inner.sig.to_token_stream()
											));
										},

										false => {},
									}
								},

								syn::ImplItem::Const(Inner) => {
									match matches!(
										Inner.vis,

										syn::Visibility::Public(_)
									) {
										true => {
											Out.push(format!(
												"{}::const {}: {}",

												Owner,

												Inner.ident,

												Inner.ty.to_token_stream()
											));
										},

										false => {},
									}
								},

								_ => {},
							}
						}
					},

					false => {},
				}
			},

			_ => {},
		}
	}

	Out.sort();

	match Out.is_empty() {
		true => Err(Error("the artifact exposes no public generated surface")),

		false => Ok(Out),
	}
}

use quote::ToTokens;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use super::super::Contract::Error::Fn as Error;
