//! # CodegenDirectoryFence::DirectoryFence::Render: render one directory fence projection
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> String`: render one fence file from the
//!   union of the shared `Runtime::Walk::Skip` `Const` lists, sorted and
//!   deduplicated, as a `Const:&[&str]` table (plus `Fn(Name) -> bool` when the
//!   target requests the wrapper), built as `quote!` tokens through
//!   `Hosted::Code::Pretty`.
//! - `Material(Target:&Target::Struct) -> String`: the canonical pre-render
//!   material over the target fields and the shared fence names.
//! - `MUST` read only the shared `Runtime::Walk::Skip` lists (mechanism: one
//!   `chain` calls over the shared `Const`s).
//! - Deterministic: the same shared lists yield identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write or compare the file; `Fn::Fn` owns that through
//!   `Generator::Codegen::Engine::Emit::Write`.

/// Render one directory fence projection.
pub fn Fn(Target: &super::Target::Struct) -> String {
	let Names = Names();

	let Header = format!(
		"# {}\n\n## Contract\n\n- `Const`: names projected from `Runtime::Walk::Skip`; do not edit.\n\n## Limits\n\n- Thin projection of the shared fence; no per-owner names.",
		Target.Header
	);

	let Visibility = match Target.Visibility.trim() {
		"" => quote! { pub },

		Other => {
			match syn::parse_str::<syn::Visibility>(Other) {
				Ok(Visibility) => quote! { #Visibility },

				Err(_) => quote! { pub },
			}
		},
	};

	let Wrapper = match Target.Wrapper {
		true => {
			quote! {
				/// Whether a watched directory entry is skipped.
				pub fn Fn(Name:&str) -> bool { Const.contains(&Name) }
			}
		},

		false => quote! {},
	};

	let Tokens = quote! {
		#![doc = #Header]

		#Visibility const Const:&[&str] = &[ #(#Names),* ];

		#Wrapper
	};

	Hosted::Code::Pretty::Fn(Tokens, "")
}

/// The canonical pre-render material over the target fields and shared fence
/// names.
pub fn Material(Target: &super::Target::Struct) -> String {
	let Names = Names();

	::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
		Target.Path,
		Target.Header,
		Target.Visibility,
		match Target.Wrapper {
			true => "wrapper",

			false => "plain",
		},
		&Names.join("\u{1f}"),
	])
}

/// The sorted, deduplicated shared directory fence names.
fn Names() -> Vec<&'static str> {
	let mut Names: Vec<&str> = Vec::new();

	for Name in ::Runtime::Walk::Skip::Build::Const
		.iter()
		.chain(::Runtime::Walk::Skip::Dependency::Const.iter())
		.chain(::Runtime::Walk::Skip::Generated::Const.iter())
		.chain(::Runtime::Walk::Skip::Cache::Const.iter())
	{
		Names.push(*Name);
	}

	Names.sort_unstable();

	Names.dedup();

	Names
}

use quote::quote;
