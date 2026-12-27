//! # Build::Resolution::Profile_Descriptor: the generated per-profile build descriptor
//!
//! One static descriptor per generated route profile, emitted by
//! `Maintain Template Profiles` from the route, preset, flavour, icon and
//! Cargo-feature tables. Build, Run, Stage, Export and Icon read the
//! descriptor instead of re-deriving the same known profile facts from the
//! environment.

/// One generated route profile's build-known values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Descriptor {
	/// The generated profile name, including the `-reactor` suffix.
	pub Name:&'static str,

	/// The base route profile name (the name without `-reactor`).
	pub Base:&'static str,

	/// Whether this is the Reactor variation of `Base`.
	pub Reactor:bool,

	/// The Cargo compiler profile (`dev` or `release`).
	pub Cargo_Profile:&'static str,

	/// The Route preset name.
	pub Preset:&'static str,

	/// The preset's shell dimension (`Tauri`, `Electron`, `Browser`, `Node`).
	pub Shell:&'static str,

	/// The preset's workbench dimension.
	pub Workbench:&'static str,

	/// The preset's extension-host dimension.
	pub ExtensionHost:&'static str,

	/// The preset's transport dimension.
	pub Transport:&'static str,

	/// The preset's compile dimension.
	pub Preset_Compile:&'static str,

	/// The Wind route id (`R1`, `R3`, ...).
	pub LandRoute:&'static str,

	/// The canonical shell variant (`Mountain`, `Electron`, ...).
	pub Variant:&'static str,

	/// The packaging pack (`workbench`, or empty).
	pub Pack:&'static str,

	/// Whether the route boots its shell at startup.
	pub Boot:bool,

	/// The `Product` environment value (the Rest product kind).
	pub Product:&'static str,

	/// The product flavour table key (`ProductFlavor`).
	pub Flavor:&'static str,

	/// The resolved icon variant key (`reactor`, `full`, `rustonly`, ...).
	pub Icon:&'static str,

	/// The route gates selected by the preset, in canonical order.
	pub Route_Features:&'static [&'static str],

	/// Whether the debug `DevLog` feature is selected.
	pub DevLog:bool,

	/// The complete canonical Cargo feature list for this profile.
	pub Features:&'static [&'static str],
}

/// Every generated route profile descriptor.
pub fn All() -> &'static [Descriptor] { &Generated::Const }

/// Find one generated route profile descriptor by its generated name.
pub fn Find(Name:&str) -> Option<&'static Descriptor> {
	Generated::Const.iter().find(|Each| Each.Name == Name)
}

/// Find the descriptor for a profile, accepting a `-reactor` suffix directly
/// and falling back to the base profile when only the base is generated.
pub fn For_Profile(Name:&str) -> Option<&'static Descriptor> {
	Find(Name)
		.or_else(|| Name.strip_suffix("-reactor").and_then(|Base| Find(Base)))
}

/// Publish the descriptor's canonical Cargo features and resolved icon key
/// into one resolved environment. Caller-supplied `CargoFeatures` are merged
/// through the shared composer instead of being overwritten.
pub fn Apply(
	Descriptor:&Descriptor,

	Environment:&mut std::collections::HashMap<String, String>,
) {
	let Supplied = Environment.get("CargoFeatures").map(String::as_str);

	let Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::From_Descriptor(
			Descriptor,
			Supplied,
		);

	if !Features.is_empty() {
		Environment.insert(String::from("CargoFeatures"), Features.join(","));
	}

	Environment
		.insert(String::from("IconVariant"), Descriptor.Icon.to_string());
}

pub mod Generated;
