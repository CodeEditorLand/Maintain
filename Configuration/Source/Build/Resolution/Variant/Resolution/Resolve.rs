//! # Build::Resolution::Variant::Resolution::Resolve: Resolve one shell variant and its flavor overlays.

/// Resolve one shell variant and its flavor overlays.
///
/// # Errors
///
/// Returns `Enum::Refused` when the variant or a flavor name is unknown, when
/// mutually exclusive overlays are selected, or when an overlay file is
/// unreadable or malformed.
pub fn Fn(
	LandRoot:&Path,

	Variant:Option<&str>,

	Flavor:Option<&str>,

	Profile:Option<&str>,
) -> Type<Resolution> {
	let Requested = Variant.map(str::trim).filter(|Each| !Each.is_empty());

	let NamedShell = Requested.and_then(Find_Shell);

	// A variant that is not one of Sky's shell names may be a flavor expression
	// such as `RustOnly+NodeFirst`. Keep the shell at the default so a conflict
	// is reported before the build asks for a profile.
	let (Shell, FlavorSpec) = match (Requested, NamedShell) {
		(Some(Name), Some(Shell)) => {
			(Shell.to_string(), Flavor.map(str::to_string))
		},

		(Some(Name), None) => {
			if !Looks_Like_Flavor(Name) {
				return Err(Enum::Refused(format!(
					"Unknown Variant '{Name}'. Known variants: {}",
					Shells().join(", ")
				)));
			}

			("Mountain".to_string(), Some(Name.to_string()))
		},

		(None, _) => ("Mountain".to_string(), Flavor.map(str::to_string)),
	};

	let mut Selected =
		match FlavorSpec.as_deref().filter(|Each| !Each.trim().is_empty()) {
			Some(Spec) => Parse_Flavor(Spec)?,

			None => Default_Flavor(&Shell),
		};

	// A bundled shell always carries the Bundled overlay, even when an explicit
	// flavor list was supplied.
	if Shell.starts_with("Bundled/")
		&& !Selected.iter().any(|Each| Each == "Bundled")
	{
		Selected.push("Bundled".to_string());
	}

	Validate_Flavor(&Selected)?;

	let Base = ::CodegenProduct::Product::Environment::WithProduction::Fn(
		LandRoot,
		Profile.is_some_and(|Name| {
			let Lower = Name.to_ascii_lowercase();

			Lower.contains("release") || Lower.contains("production")
		}),
	)?;

	let mut Environment:BBTreeMap<String, String> = Base.into_iter().collect();

	for Name in &Selected {
		Apply_Overlay(LandRoot, Name, &mut Environment)?;
	}

	Apply_Shell(&Shell, &mut Environment);

	// One icon variant per resolved build identity. The build driver, the
	// Tauri override and `Maintain Icon` all read this key instead of deriving
	// their own answer from the raw shell name. A generated route profile owns
	// its icon in the descriptor; only a custom profile without a descriptor
	// falls back to the flavour overlays.
	let IconVariant = Profile
		.and_then(crate::Build::Resolution::Profile_Descriptor::Icon_Of_Profile)
		.and_then(::Icon::Variant::Enum::From_Key)
		.unwrap_or_else(|| ::Icon::Variant::Enum::Of_Flavors(&Selected));

	let _ = Environment
		.insert(String::from("IconVariant"), IconVariant.Key().to_string());

	let Tiers:BBTreeMap<String, String> = Environment
		.iter()
		.filter(|(Key, _)| Key.starts_with("Tier"))
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	let Workbench = Workbench_Entry(&Shell);

	let Shell_Page = Shell_Page(&Shell);

	let ProductFlavor =
		Environment.get("ProductFlavor").cloned().unwrap_or_default();

	let Digest = Digest_Of(
		&Shell,
		&Shell_Page,
		&Workbench,
		&Selected,
		&Environment,
		&Tiers,
	);

	Ok(Resolution {
		Variant:Shell,
		Shell:Shell_Page,
		Workbench,
		Flavor:Selected,
		Environment,
		Tiers,
		Digest,
	})
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};

use crate::Build::Resolution::Variant::{
	Flavor::{
		Default_Flavor::Fn as Default_Flavor,
		Exclusive::Const as Exclusive,
		Find_Shell::Fn as Find_Shell,
		Flavors::Const as Flavors,
		Looks_Like_Flavor::Fn as Looks_Like_Flavor,
		Parse_Flavor::Fn as Parse_Flavor,
		Validate_Flavor::Fn as Validate_Flavor,
	},
	Overlay::{Apply_Overlay::Fn as Apply_Overlay, Unquote::Fn as Unquote},
	Resolution::{
		Default_Profile::Fn as Default_Profile,
		Print::Fn as Print,
		Resolution::Struct as Resolution,
	},
	Route::{
		Canonical_Route::Fn as Canonical_Route,
		Presets::Const as Presets,
		Route_Env::Fn as Route_Env,
		Route_Of::Fn as Route_Of,
		Shells::Fn as Shells,
	},
	Shell::{
		Apply_Shell::Fn as Apply_Shell,
		Digest_Of::Fn as Digest_Of,
		Shell_Page::Fn as Shell_Page,
		Workbench_Entry::Fn as Workbench_Entry,
	},
};
use self::Fn as Resolve;
