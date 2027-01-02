//! # CodegenIdentity::Identity::Render::Rust: render the typed identity as Rust constants
//!
//! ## Contract
//!
//! - `Fn(Identity:&Struct) -> String`: render the resolved product identity as
//!   `quote!` `pub const` items (`Hosted::Code::Literal` values,
//!   `Hosted::Code::Pretty` formatting) mirroring the TypeScript module names
//!   (`ProductNameShort`, `ProductURLProtocol`, ...); optional fields appear
//!   only when carried; the `extensionsGallery` object projects the four
//!   `ProductExtensionsGallery*` constants; `IdentityField`/`Identity_Fields`
//!   project every product identity field with its override key and generated
//!   value.
//! - Deterministic: the same identity yields identical text; no timestamps.
//!
//! ## Classification
//!
//! - The Rust constants and `Identity_Fields` rows are the same typed
//!   value-atom projection as the TypeScript `ProductIdentity` modules; every
//!   value derives from `IdentityTyped` resolved from
//!   `Element/Sky/Public/product.json`. `Identity_Fields` rows carry the
//!   product key, override key and generated value for environment and identity
//!   consumers; they are field descriptors over the value atoms, not a second
//!   Container registry.
//!
//! ## Limits
//!
//! - Does not write the module; `Fn::Fn` owns the write decision through
//!   `Generator::Codegen::Engine::Emit::Write`, which stamps the provenance
//!   banner.

/// Render the resolved identity as Rust constants.
pub fn Fn(Identity: &IdentityTyped) -> String {
	let mut Items: Vec<proc_macro2::TokenStream> = Vec::new();

	fn Constant(Name: &str, Value: &str) -> proc_macro2::TokenStream {
		let Ident =
			syn::parse_str::<syn::Ident>(Name).expect("identity constant name");

		let Doc =
			format!("{Name} projected from Element/Sky/Public/product.json.");

		let Value = Hosted::Code::Literal::Fn(Value);

		quote! {
			#[doc = #Doc]
			pub const #Ident:&str = #Value;
		}
	}

	Items.push(Constant("ProductNameShort", &Identity.NameShort));

	Items.push(Constant("ProductNameLong", &Identity.NameLong));

	Items.push(Constant("ProductApplicationName", &Identity.ApplicationName));

	Items.push(Constant("ProductDataFolderName", &Identity.DataFolderName));

	Items.push(Constant("ProductVersion", &Identity.Version));

	Items.push(Constant("ProductCommit", &Identity.Commit));

	if let Some(Quality) = &Identity.Quality {
		Items.push(Constant("ProductQuality", Quality));
	}

	Items.push(Constant("ProductURLProtocol", &Identity.URLProtocol));

	Items.push(Constant(
		"ProductServerApplicationName",
		&Identity.ServerApplicationName,
	));

	if let Some(Embedder) = &Identity.EmbedderIdentifier {
		Items.push(Constant("ProductEmbedderIdentifier", Embedder));
	}

	if let Some(Bundle) = &Identity.DarwinBundleIdentifier {
		Items.push(Constant("ProductDarwinBundleIdentifier", Bundle));
	}

	if let Some(License) = &Identity.LicenseURL {
		Items.push(Constant("ProductLicenseURL", License));
	}

	if let Some(Report) = &Identity.ReportIssueURL {
		Items.push(Constant("ProductReportIssueURL", Report));
	}

	if let Some(Server) = &Identity.ServerDataFolderName {
		Items.push(Constant("ProductServerDataFolderName", Server));
	}

	let Gallery = Identity.ExtensionsGallery.as_ref();

	fn Gallery_Text<'a>(
		Gallery: Option<&'a serde_json::Value>,
		Name: &str,
	) -> &'a str {
		Gallery
			.and_then(|Value| Value.as_object())
			.and_then(|Object| Object.get(Name))
			.and_then(|Value| Value.as_str())
			.unwrap_or("")
	}

	Items.push(Constant(
		"ProductExtensionsGalleryServiceURL",
		Gallery_Text(Gallery, "serviceUrl"),
	));

	Items.push(Constant(
		"ProductExtensionsGalleryItemURL",
		Gallery_Text(Gallery, "itemUrl"),
	));

	Items.push(Constant(
		"ProductExtensionsGalleryResourceURLTemplate",
		Gallery_Text(Gallery, "resourceUrlTemplate"),
	));

	let Pins: Vec<&str> = match Gallery
		.and_then(|Value| Value.as_object())
		.and_then(|Object| Object.get("trustedSignerSHA256"))
	{
		Some(serde_json::Value::String(Text)) => vec![Text.as_str()],

		Some(serde_json::Value::Array(Items)) => {
			Items.iter().filter_map(serde_json::Value::as_str).collect()
		},

		_ => Vec::new(),
	};

	let Pin_Values: Vec<String> =
		Pins.iter().map(|Pin| Hosted::Code::Literal::Fn(Pin)).collect();

	Items.push(quote! {
		/// ProductExtensionsGalleryTrustedSignerSHA256 projected from Element/Sky/Public/product.json.
		pub const ProductExtensionsGalleryTrustedSignerSHA256:&[&str] = &[ #(#Pin_Values),* ];
	});

	let Shared_Data_Folder_Name = Identity
		.Configuration
		.get("sharedDataFolderName")
		.and_then(serde_json::Value::as_str)
		.unwrap_or(&Identity.DataFolderName);

	let Shared_Literal = Hosted::Code::Literal::Fn(Shared_Data_Folder_Name);

	let Some_Shared = quote! { Some(#Shared_Literal) };

	let Field = |Key: &str,
	             Override: &str,
	             Value: proc_macro2::TokenStream|
	 -> proc_macro2::TokenStream {
		let Key = Hosted::Code::Literal::Fn(Key);
		let Override = Hosted::Code::Literal::Fn(Override);
		quote! { IdentityField { Key:#Key, Override:#Override, Value:#Value } }
	};

	let Embedder_Value = match Identity.EmbedderIdentifier {
		Some(_) => quote! { Some(ProductEmbedderIdentifier) },
		None => quote! { None },
	};

	let Quality_Value = match Identity.Quality {
		Some(_) => quote! { Some(super::BuildInfo::Channel) },
		None => quote! { None },
	};

	let Fields = [
		Field(
			"applicationName",
			"ProductApplicationName",
			quote! { Some(ProductApplicationName) },
		),
		Field(
			"commit",
			"ProductCommit",
			quote! { Some(super::BuildInfo::Commit) },
		),
		Field(
			"dataFolderName",
			"ProductDataFolderName",
			quote! { Some(ProductDataFolderName) },
		),
		Field(
			"embedderIdentifier",
			"ProductEmbedderIdentifier",
			Embedder_Value,
		),
		Field("nameLong", "ProductNameLong", quote! { Some(ProductNameLong) }),
		Field(
			"nameShort",
			"ProductNameShort",
			quote! { Some(super::BuildInfo::Product) },
		),
		Field("quality", "ProductQuality", Quality_Value),
		Field(
			"serverApplicationName",
			"ProductServerApplicationName",
			quote! { Some(ProductServerApplicationName) },
		),
		Field("sharedDataFolderName", "ProductDataFolderName", Some_Shared),
		Field(
			"urlProtocol",
			"ProductURLProtocol",
			quote! { Some(ProductURLProtocol) },
		),
		Field(
			"version",
			"ProductVersion",
			quote! { Some(super::BuildInfo::Version) },
		),
	];

	let Tokens = quote! {
		/// One product identity field: the product.json key, the `Product*`
		/// environment override key, and the generated identity value.
		pub struct IdentityField {
			pub Key:&'static str,

			pub Override:&'static str,

			pub Value:Option<&'static str>,
		}

		/// Every product identity field projected from Element/Sky/Public/product.json.
		pub const Identity_Fields:&[IdentityField] = &[ #(#Fields),* ];

		#(#Items)*
	};

	let Header = "//! # ProductIdentity: generated product identity constants\n//!\n//! Projected from `Element/Sky/Public/product.json` by `Maintain Codegen Identity`;\n//! consume through `Common::Generated::ProductIdentity`. Do not edit by hand.";

	Hosted::Code::Pretty::Fn(Tokens, Header)
}

use quote::quote;

use super::super::Typed::IdentityTyped;
