//! # Template::Profiles::Source: the authored route-to-Cargo-profile pairings

/// The authored pairing source, relative to the Land root.
pub const SourcePath: &str = ".config/land/profiles.toml";

/// One authored route-to-Cargo-profile pairing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pairing {
	pub Cargo_Profile: String,
}

/// Read the authored route→Cargo profile pairings.
///
/// # Errors
///
/// Returns an error when the source is missing, unreadable, malformed, names
/// an unsupported version, or a pairing has no non-empty `cargo_profile`.
pub fn Fn(LandRoot: &Path) -> Result<BBTreeMap<String, Pairing>, String> {
	let At = LandRoot.join(SourcePath);

	let Text = M!((Hosted::Scan::File::Text(&At)) |> Context(At.display()))?;

	let Value: toml::Value =
		M!((toml::from_str(&Text)) |> Context(At.display()))?;

	let Version = Value
		.get("version")
		.and_then(toml::Value::as_integer)
		.ok_or_else(|| format!("{}: missing integer version", At.display()))?;

	if Version != 1 {
		return Err(format!(
			"{}: unsupported version {Version}; expected 1",
			At.display()
		));
	}

	let Pairs = Value
		.get("pair")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| format!("{}: missing [pair] table", At.display()))?;

	let mut Out: BBTreeMap<String, Pairing> = BBTreeMap::new();

	for (Name, Entry) in Pairs {
		let Cargo_Profile = Entry
			.get("cargo_profile")
			.and_then(toml::Value::as_str)
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				format!(
					"{}: pair {Name} has no non-empty cargo_profile",
					At.display()
				)
			})?;

		Out.insert(
			Name.clone(),
			Pairing { Cargo_Profile: Cargo_Profile.to_string() },
		);
	}

	Ok(Out)
}

/// Validates one Pairing row: Cargo_Profile is required.
pub fn Validate_Pairing(Body: &Pairing) -> Result<(), String> {
	if Body.Cargo_Profile.trim().is_empty() {
		return Err(String::from(
			"ConfigurationPairing: Cargo_Profile is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationPairing Container kind (`Body = Pairing`).
Common::Define_Notice_Kind!(
	PairingKind,
	"ConfigurationPairing",
	Pairing,
	Columns = ["Cargo_Profile"],
	Validate = Validate_Pairing
);

/// Canonical Container row for one Pairing.
pub type PairingContainer = Common::Notice::Row<PairingKind>;

impl Pairing {
	/// Wraps this Pairing row as one canonical Container row.
	pub fn As_Container(&self) -> PairingContainer {
		PairingContainer::From_Body(
			format!("ConfigurationPairing:{}", self.Cargo_Profile),
			self.clone(),
		)
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
