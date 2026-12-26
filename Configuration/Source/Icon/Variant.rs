//! # Icon::Variant: the icon variant key and its accent and mark recipes

/// The icon variants the product exposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	Default,

	RustOnly,

	NodeFirst,

	Full,

	Bundled,

	Embedded,
}

impl Enum {

	/// Resolve the icon variant from the selected flavour overlays.
	pub fn Of_Flavors(Flavor:&[String]) -> Self {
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
	pub fn Of_Environment(
		Environment:&std::collections::HashMap<String, String>,
	) -> Self {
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

	/// Parse one stable icon variant key.
	pub fn From_Key(Key:&str) -> Option<Self> {
		if Key.eq_ignore_ascii_case("default") {
			Some(Self::Default)
		} else if Key.eq_ignore_ascii_case("rustonly") {
			Some(Self::RustOnly)
		} else if Key.eq_ignore_ascii_case("nodefirst") {
			Some(Self::NodeFirst)
		} else if Key.eq_ignore_ascii_case("full") {
			Some(Self::Full)
		} else if Key.eq_ignore_ascii_case("bundled") {
			Some(Self::Bundled)
		} else if Key.eq_ignore_ascii_case("embedded") {
			Some(Self::Embedded)
		} else {
			None
		}
	}

	/// The stable key used in output paths and the build environment.
	pub fn Key(self) -> &'static str {
		match self {
			Self::Default => "default",

			Self::RustOnly => "rustonly",

			Self::NodeFirst => "nodefirst",

			Self::Full => "full",

			Self::Bundled => "bundled",

			Self::Embedded => "embedded",
		}
	}

	/// The display name used in reports.
	pub fn Label(self) -> &'static str {
		match self {
			Self::Default => "Default",

			Self::RustOnly => "RustOnly",

			Self::NodeFirst => "NodeFirst",

			Self::Full => "Full",

			Self::Bundled => "Bundled",

			Self::Embedded => "Embedded",
		}
	}

	/// The accent written into the SVG's `data-icon-role="accent"` slots.
	pub fn Accent(self) -> &'static str {
		match self {
			Self::Default => "#151515",

			Self::RustOnly => "#CE422B",

			Self::NodeFirst => "#68A063",

			Self::Full => "#3178C6",

			Self::Bundled => "#8B5CF6",

			Self::Embedded => "#8B5CF6",
		}
	}

	/// The fill of the icon's second (mark) rectangle.
	pub fn Mark_Fill(self) -> &'static str {
		match self {
			Self::Embedded => "#111111",

			_ => "#151515",
		}
	}

	/// The fill-opacity of the icon's second (mark) rectangle.
	pub fn Mark_Opacity(self) -> &'static str {
		match self {
			Self::Embedded => "1",

			_ => "0.21",
		}
	}
}
