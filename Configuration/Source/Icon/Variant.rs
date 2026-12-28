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

	Reactor,
}

impl Enum {

	/// Every exposed icon variant, in report order.
	pub const All:&[Self] = &[
		Self::Default,

		Self::RustOnly,

		Self::NodeFirst,

		Self::Full,

		Self::Bundled,

		Self::Embedded,

		Self::Reactor,
	];

	/// Resolve the icon variant from the selected flavour overlays.
	pub fn Of_Flavors(Flavor:&[String]) -> Self {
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
	pub fn Of_Environment(
		Environment:&std::collections::HashMap<String, String>,
	) -> Self {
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

	/// Resolve one generated route profile's icon variant from its static
	/// descriptor without re-reading the environment tables.
	pub fn Of_Profile(Name:&str) -> Option<Self> {
		crate::Build::Resolution::Profile_Descriptor::For_Profile(Name)
			.and_then(|Each| Self::From_Key(Each.Icon))
	}

	/// Resolve the icon identity from a Cargo feature list.
	///
	/// The Reactor identity wins over tier and packaging icons because those
	/// flavours describe routing and packaging, while these features select the
	/// opt-in Reactor/Proactor core. `RestReactorBuild` is Rest's reactor gate;
	/// every other recognized gate is Mountain's `Reactor*` family.
	pub fn Of_Features(Features:&str) -> Option<Self> {
		let Reactor = Features
			.split(|Each:char| {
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
		} else if Key.eq_ignore_ascii_case("reactor") {
			Some(Self::Reactor)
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

			Self::Reactor => "reactor",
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

			Self::Reactor => "Reactor",
		}
	}

	/// The Land-local SVG art source for this variant, relative to
	/// `Element/Mountain`.
	pub fn Source_File(self) -> &'static str {
		match self {
			Self::Reactor => "app-icon-reactor.svg",

			_ => "app-icon.svg",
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

			Self::Reactor => "#06B6D4",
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
