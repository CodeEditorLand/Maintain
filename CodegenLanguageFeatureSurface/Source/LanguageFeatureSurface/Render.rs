//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface::Render: render Mountain's ILanguageFeaturesService map
//!
//! ## Contract
//!
//! - `Map(<Derived>) -> String`: render `ILanguageFeaturesService.rs` under the
//!   fenced `LanguageFeatureSurface.md` header (plain `//` comments, never
//!   inner `//!` docs or `#![...]` attributes because `Library/Generated.rs`
//!   pulls the artifact in with `include!`) with the three `#[cfg(feature =
//!   "Surface_Generated")]` functions: the artifact function
//!   (`ProviderType::DTOProviderType -> Option<&'static str>` surface),
//!   `Provide_Method` and `Prepare_Method`.
//! - `MUST` render every arm from the one
//!   `Derive::LanguageFeatureSurfaceDerive` passed in.
//!
//! ## Limits
//!
//! - Rust output is formatted by `Hosted::Code::Pretty` (prettyplease).
//! - Arm `quote!` construction and prettyplease stay intentionally serial:
//!   `proc_macro2::TokenStream` is `!Send`/`!Sync`; the verb has one output
//!   file and stays on the shared `Emit::Skip::Fn`/`Emit::Write` path.
//! - Does not emit redb rows or JSON.
//! - Does not probe the pre-render cache or write; `Fn::Fn` owns that through
//!   `Generator::Codegen::Engine::Emit::Skip`.

/// Render the `ProviderType` language-feature surface map.
pub fn Map(Derived: &Derive::LanguageFeatureSurfaceDerive) -> String {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(include_str!(
		"LanguageFeatureSurface.md"
	));

	let Arms: Vec<TokenStream> = Derived
		.Surfaces
		.iter()
		.map(|Pair| {
			let Variant = Hosted::Code::Ident::Fn(&Pair.Key);

			let Surface = &Pair.Value;

			quote::quote! {
				ProviderType::DTOProviderType::#Variant => Some(#Surface)
			}
		})
		.collect();

	let Provide_Arms: Vec<TokenStream> = Derived
		.Provides
		.iter()
		.map(|Pair| {
			let Variant = Hosted::Code::Ident::Fn(&Pair.Key);

			let Method = &Pair.Value;

			quote::quote! {
				ProviderType::DTOProviderType::#Variant => Some(#Method)
			}
		})
		.collect();

	let Prepare_Arms: Vec<TokenStream> = Derived
		.Prepares
		.iter()
		.map(|Pair| {
			let Operation = &Pair.Key;

			let Method = &Pair.Value;

			quote::quote! {
				#Operation => Some(#Method)
			}
		})
		.collect();

	let Registration_Arms: Vec<TokenStream> = Derived
		.Registrations
		.iter()
		.map(|Pair| {
			let Variant = Hosted::Code::Ident::Fn(&Pair.Key);

			let Wire = &Pair.Value;

			quote::quote! {
				(#Wire, ProviderType::DTOProviderType::#Variant)
			}
		})
		.collect();

	let Function = Hosted::Code::Ident::Fn(Constants::Interface);

	Hosted::Code::Pretty::Fn(
		quote::quote! {
			#[cfg(feature = "Surface_Generated")]
			pub fn #Function(feature_type:ProviderType::DTOProviderType) -> Option<&'static str> {
				match feature_type {
					#(#Arms,)*
					_ => None,
				}
			}

			#[cfg(feature = "Surface_Generated")]
			pub fn Provide_Method(feature_type:ProviderType::DTOProviderType) -> Option<&'static str> {
				match feature_type {
					#(#Provide_Arms,)*
					_ => None,
				}
			}

			#[cfg(feature = "Surface_Generated")]
			pub fn Prepare_Method(operation:&str) -> Option<&'static str> {
				match operation {
					#(#Prepare_Arms,)*
					_ => None,
				}
			}

			#[doc = "Legacy snake-case provider registration wires `(wire, kind)`, derived from the ProviderType surface and the owned legacy wire policy; compiled in every build (not gated by `Surface_Generated`)."]
			pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[
				#(#Registration_Arms,)*
			];
		},
		&Header,
	)
}

use proc_macro2::TokenStream;
use quote::quote;

use super::{Constants, Derive};
