//! # Icon::Variant: the icon variant key and its accent and mark recipes
//!
//! ## Contract
//!
//! - `IconVariant`: every exposed variant with its stable key, display label,
//!   SVG source file, accent and mark recipe, declared once through
//!   `Define_Icon_Variants!`; `All`, `From_Key` and every metadata accessor are
//!   generated from that one table.
//! - `Of_Flavors`, `Of_Environment` and `Of_Features`: the flavour, environment
//!   and Cargo-feature resolution rules; they are logic only and own no variant
//!   list.
//!
//! ## Limits
//!
//! - Leaf crate data and resolution helpers; SVG rendering and rasterization
//!   live in `SVG`/`Raster`.

/// Declares the one icon variant table: enum variants plus their stable key,
/// display label, SVG source file, accent and mark recipe. `All`, `From_Key`
/// and every metadata accessor are generated from the same rows.
macro_rules! Define_Icon_Variants {
	($(
		$Variant:ident => {
			Key: $Key:expr,
			Label: $Label:expr,
			Source_File: $Source_File:expr,
			Accent: $Accent:expr,
			Mark_Fill: $Mark_Fill:expr,
			Mark_Opacity: $Mark_Opacity:expr,
		}
	),+ $(,)?
) => {
		/// The icon variants the product exposes.
		#[derive(Debug, Clone, Copy, PartialEq, Eq)]
		pub enum IconVariant { $($Variant),+ }

		impl IconVariant {
			/// Every exposed icon variant, in report order.
			pub const All: &[Self] = &[$(Self::$Variant),+];

			/// Parse one stable icon variant key.
			pub fn From_Key(Key: &str) -> Option<Self> {
				Self::All
					.iter()
					.copied()
					.find(|Each| Each.Key().eq_ignore_ascii_case(Key))
			}

			/// The stable key used in output paths and the build environment.
			pub fn Key(self) -> &'static str {
				match self {
					$(Self::$Variant => $Key),+
				}
			}

			/// The display name used in reports.
			pub fn Label(self) -> &'static str {
				match self {
					$(Self::$Variant => $Label),+
				}
			}

			/// The Land-local SVG art source for this variant, relative to
			/// `Element/Mountain`.
			pub fn Source_File(self) -> &'static str {
				match self {
					$(Self::$Variant => $Source_File),+
				}
			}

			/// The accent written into the SVG's `data-icon-role="accent"` slots.
			pub fn Accent(self) -> &'static str {
				match self {
					$(Self::$Variant => $Accent),+
				}
			}

			/// The fill of the icon's second (mark) rectangle.
			pub fn Mark_Fill(self) -> &'static str {
				match self {
					$(Self::$Variant => $Mark_Fill),+
				}
			}

			/// The fill-opacity of the icon's second (mark) rectangle.
			pub fn Mark_Opacity(self) -> &'static str {
				match self {
					$(Self::$Variant => $Mark_Opacity),+
				}
			}
		}
	};
}

/// The one icon variant declaration: exact keys, labels, source files, accents
/// and mark recipes in report order.
Define_Icon_Variants!(
	Default => {
		Key: "default",
		Label: "Default",
		Source_File: "app-icon.svg",
		Accent: "#151515",
		Mark_Fill: "#151515",
		Mark_Opacity: "0.21",
	},
	RustOnly => {
		Key: "rustonly",
		Label: "RustOnly",
		Source_File: "app-icon.svg",
		Accent: "#CE422B",
		Mark_Fill: "#151515",
		Mark_Opacity: "0.21",
	},
	NodeFirst => {
		Key: "nodefirst",
		Label: "NodeFirst",
		Source_File: "app-icon.svg",
		Accent: "#68A063",
		Mark_Fill: "#151515",
		Mark_Opacity: "0.21",
	},
	Full => {
		Key: "full",
		Label: "Full",
		Source_File: "app-icon.svg",
		Accent: "#3178C6",
		Mark_Fill: "#151515",
		Mark_Opacity: "0.21",
	},
	Bundled => {
		Key: "bundled",
		Label: "Bundled",
		Source_File: "app-icon.svg",
		Accent: "#8B5CF6",
		Mark_Fill: "#151515",
		Mark_Opacity: "0.21",
	},
	Embedded => {
		Key: "embedded",
		Label: "Embedded",
		Source_File: "app-icon.svg",
		Accent: "#8B5CF6",
		Mark_Fill: "#111111",
		Mark_Opacity: "1",
	},
	Reactor => {
		Key: "reactor",
		Label: "Reactor",
		Source_File: "app-icon-reactor.svg",
		Accent: "#06B6D4",
		Mark_Fill: "#151515",
		Mark_Opacity: "0.21",
	},
);

impl IconVariant {
	/// Resolve the icon variant from the selected flavour overlays.
	pub fn Of_Flavors(Flavor: &[String]) -> Self {
		if Flavor.iter().any(|Each| Each.eq_ignore_ascii_case("Reactor")) {
			return Self::Reactor;
		}

		if Flavor.iter().any(|Each| Each == "Bundled") {
			return Self::Bundled;
		}

		if Flavor.iter().any(|Each| Each == "RustOnly") {
			return Self::RustOnly;
		}

		if Flavor.iter().any(|Each| Each == "NodeFirst") {
			return Self::NodeFirst;
		}

		if Flavor.iter().any(|Each| Each == "Full") {
			return Self::Full;
		}

		Self::Default
	}

	/// Resolve the icon variant from the resolved build environment.
	///
	/// The build resolver publishes `IconVariant`; profile builds that do not
	/// pass through the flavour resolver fall back to the shell's default
	/// flavour.
	pub fn Of_Environment(Environment: &BBTreeMap<String, String>) -> Self {
		if Environment.get("IconVariant").and_then(|Key| Self::From_Key(Key))
			== Some(Self::Reactor)
		{
			return Self::Reactor;
		}

		if let Some(Features) = Environment.get("CargoFeatures") {
			if let Some(Variant) = Self::Of_Features(Features) {
				return Variant;
			}
		}

		if let Some(Key) = Environment.get("IconVariant") {
			if let Some(Variant) = Self::From_Key(Key) {
				return Variant;
			}
		}

		// Embedded routes (`Minimal` and `Embedded` presets) are not a flavour
		// overlay, so the route preset is the one place that names them.
		if let Some(Preset) = Environment.get("LandPreset") {
			if Preset.eq_ignore_ascii_case("Minimal")
				|| Preset.eq_ignore_ascii_case("Embedded")
			{
				return Self::Embedded;
			}
		}

		let Shell =
			Environment.get("Variant").map(String::as_str).unwrap_or("");

		if Environment
			.get("Pack")
			.map(String::as_str)
			.unwrap_or("")
			.eq_ignore_ascii_case("workbench")
			|| Shell.starts_with("Bundled/")
		{
			return Self::Bundled;
		}

		match Shell {
			"Node" => Self::NodeFirst,

			"Electron" => Self::Full,

			"Mountain" | "Mountain/WebviewHost" => Self::RustOnly,

			_ => Self::Default,
		}
	}

	/// Resolve the icon identity from a Cargo feature list.
	///
	/// The Reactor identity wins over tier and packaging icons because those
	/// flavours describe routing and packaging, while these features select the
	/// opt-in Reactor/Proactor core. `RestReactorBuild` is Rest's reactor gate;
	/// every other recognized gate is Mountain's `Reactor*` family.
	pub fn Of_Features(Features: &str) -> Option<Self> {
		let Reactor = Features
			.split(|Each: char| {
				Each == ',' || Each == '+' || Each.is_whitespace()
			})
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.any(|Each| {
				Each == "RestReactorBuild"
					|| Each.starts_with("Reactor")
					|| Each.starts_with("Proactor")
			});

		Reactor.then_some(Self::Reactor)
	}
}

use bbtree::unsync::BBTreeMap;
