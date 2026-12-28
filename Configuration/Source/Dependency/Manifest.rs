//! # Dependency::Manifest: the one typed upstream and dependency pin manifest
//!
//! ## Contract
//!
//! - `Schema` is `Land.DependencyManifest/1`.
//! - `Struct` carries the upstream versions, the pinned Cargo crates, the
//!   pinned upstream product extensions, the root gitlinks and the package
//!   manager pins.
//! - `Static()` returns the one authored manifest; every projection and drift
//!   check reads it.
//! - `Validate` refuses a malformed manifest: wrong schema, an empty required
//!   value, a non-40-hex revision, a non-64-hex extension SHA-256, a leading
//!   `=` on a crate version, a duplicate crate/extension/gitlink pin, or a
//!   Tauri version that disagrees between `Upstream`, the `tauri` crate pins
//!   and the Tauri CLI pin.
//! - `Render` writes the canonical key/value text whose SHA-256 is the
//!   manifest provenance digest.
//!
//! ## Limits
//!
//! - Does not read any target; `Project` reads the targets and `Drift`
//!   compares them with this manifest.
//! - Does not verify a semantic version beyond a non-empty bare string; the
//!   targets carry the exact version text.

/// Schema tag of the typed dependency manifest.
pub const Schema:&str = "Land.DependencyManifest/1";

/// The one typed upstream and dependency pin manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {
	/// The schema tag.
	pub Schema:&'static str,

	/// The pinned upstream runtime and toolchain versions.
	pub Upstream:Upstream::Struct,

	/// The pinned Cargo crate versions.
	pub Crates:&'static [Crate_Pin::Struct],

	/// The pinned upstream product extensions.
	pub Extensions:&'static [Extension::Struct],

	/// The root gitlink pins.
	pub Gitlinks:&'static [Gitlink::Struct],

	/// The package-manager pins.
	pub Package_Manager:Package_Manager::Struct,
}

/// The one authored manifest.
pub fn Static() -> Struct {
	Struct {
		Schema,

		Upstream:Upstream::Struct {
			VSCodeRevision:"c3f5c41d66ddea451fbce015b1e5c5e0fd31ac99",

			VSCodeVersion:"1.152.0",

			TauriVersion:"2.13.1",

			ElectronVersion:"45.8.2",

			ElectronMSBuildID:"16369607",

			NodeVersion:"24.22.3",

			RustToolchain:"nightly",
		},

		Crates:crate::Dependency::Crates::ROWS,

		Extensions:crate::Dependency::Extension::ROWS,

		Gitlinks:crate::Dependency::Gitlink::ROWS,

		Package_Manager:Package_Manager::Struct {
			PnpmVersion:"12.30.1",

			PnpmIntegrity:"sha512.d097715d3b7b03933428fe0674dbcebd8feba73d08a05d9e0280138846b4aefecf56d8bf809fca0cd7e7362f28e16cb5fdd5fcd9effd5b44269da9895d4ac7a9",

			TauriCLI:"2.13.1",

			LockfileVersion:"9.0",

			Overrides:Package_Manager::OVERRIDES,

			Package_Extensions:Package_Manager::PACKAGE_EXTENSIONS,
		},
	}
}

/// Whether `Value` is exactly `Length` lowercase hexadecimal characters.
fn Is_Hex(Value:&str, Length:usize) -> bool {
	Value.len() == Length
		&& Value
			.bytes()
			.all(|Byte| Byte.is_ascii_digit() || (b'a'..=b'f').contains(&Byte))
}

/// Validate the manifest structure and its internal cross-field invariants.
///
/// # Errors
///
/// Returns the first malformed or inconsistent field.
pub fn Validate(Manifest:&Struct) -> Result<(), String> {
	if Manifest.Schema != Schema {
		return Err(format!(
			"schema is `{}`, expected `{Schema}`",
			Manifest.Schema
		));
	}

	let Upstream = &Manifest.Upstream;

	if !Is_Hex(Upstream.VSCodeRevision, 40) {
		return Err(String::from(
			"Upstream.VSCodeRevision must be 40 lowercase hexadecimal characters",
		));
	}

	for (Name, Value) in [
		("Upstream.VSCodeVersion", Upstream.VSCodeVersion),
		("Upstream.TauriVersion", Upstream.TauriVersion),
		("Upstream.ElectronVersion", Upstream.ElectronVersion),
		("Upstream.ElectronMSBuildID", Upstream.ElectronMSBuildID),
		("Upstream.NodeVersion", Upstream.NodeVersion),
		("Upstream.RustToolchain", Upstream.RustToolchain),
	] {
		if Value.is_empty() {
			return Err(format!("{Name} is empty"));
		}
	}

	let mut Crates:BTreeSet<(&'static str, &'static str)> = BTreeSet::new();

	for Pin in Manifest.Crates {
		if Pin.Name.is_empty() || Pin.Version.is_empty() {
			return Err(String::from("a crate pin needs a name and a version"));
		}

		if Pin.Version.starts_with('=') {
			return Err(format!(
				"crate pin `{}` keeps a leading `=`; store the bare version",
				Pin.Name
			));
		}

		if !Crates.insert((Pin.Section.As_Str(), Pin.Name)) {
			return Err(format!(
				"duplicate crate pin {} `{}`",
				Pin.Section.As_Str(),
				Pin.Name
			));
		}
	}

	for Section in [Crate_Pin::Section::Workspace, Crate_Pin::Section::Patch] {
		let Found = Manifest
			.Crates
			.iter()
			.find(|Each| Each.Name == "tauri" && Each.Section == Section);

		match Found {
			Some(Pin) if Pin.Version == Upstream.TauriVersion => {},

			Some(Pin) => {
				return Err(format!(
					"tauri {} pin {} differs from Upstream.TauriVersion {}",
					Section.As_Str(),
					Pin.Version,
					Upstream.TauriVersion
				));
			},

			None => {
				return Err(format!(
					"Crates is missing the tauri {} pin",
					Section.As_Str()
				));
			},
		}
	}

	if Manifest.Package_Manager.TauriCLI != Upstream.TauriVersion {
		return Err(format!(
			"Package_Manager.TauriCLI {} differs from Upstream.TauriVersion {}",
			Manifest.Package_Manager.TauriCLI, Upstream.TauriVersion
		));
	}

	let mut Extension_Names:BTreeSet<&'static str> = BTreeSet::new();

	for Pin in Manifest.Extensions {
		if Pin.Name.is_empty() || Pin.Version.is_empty() {
			return Err(String::from(
				"an extension pin needs a name and a version",
			));
		}

		if !Hosted::Digest::Is_Valid::Fn(Pin.SHA256) {
			return Err(format!(
				"extension pin `{}` sha256 is not 64 hexadecimal characters",
				Pin.Name
			));
		}

		if !Extension_Names.insert(Pin.Name) {
			return Err(format!("duplicate extension pin `{}`", Pin.Name));
		}
	}

	let mut Gitlink_Paths:BTreeSet<&'static str> = BTreeSet::new();

	for Pin in Manifest.Gitlinks {
		if Pin.Path.is_empty() || Pin.URL.is_empty() || Pin.Branch.is_empty() {
			return Err(String::from(
				"a gitlink pin needs a path, url and branch",
			));
		}

		if !Is_Hex(Pin.Revision, 40) {
			return Err(format!(
				"gitlink `{}` revision must be 40 lowercase hexadecimal characters",
				Pin.Path
			));
		}

		if !Gitlink_Paths.insert(Pin.Path) {
			return Err(format!("duplicate gitlink pin `{}`", Pin.Path));
		}
	}

	let Manager = &Manifest.Package_Manager;

	for (Name, Value) in [
		("Package_Manager.PnpmVersion", Manager.PnpmVersion),
		("Package_Manager.PnpmIntegrity", Manager.PnpmIntegrity),
		("Package_Manager.LockfileVersion", Manager.LockfileVersion),
	] {
		if Value.is_empty() {
			return Err(format!("{Name} is empty"));
		}
	}

	for Override in Manager.Overrides {
		if Override.Name.is_empty() || Override.Version.is_empty() {
			return Err(String::from(
				"a pnpm override pin needs a name and a version",
			));
		}
	}

	for Extension in Manager.Package_Extensions {
		if Extension.Name.is_empty()
			|| Extension.Dependency.is_empty()
			|| Extension.Version.is_empty()
		{
			return Err(String::from(
				"a pnpm package extension pin needs a name, a dependency and a version",
			));
		}
	}

	Ok(())
}

/// Render the canonical key/value text whose SHA-256 is the manifest digest.
pub fn Render(Manifest:&Struct) -> String {
	let mut Lines:Vec<String> = Vec::new();

	Lines.push(format!("Schema={}", Manifest.Schema));

	Lines.push(format!(
		"Upstream.VSCodeRevision={}",
		Manifest.Upstream.VSCodeRevision
	));

	Lines.push(format!(
		"Upstream.VSCodeVersion={}",
		Manifest.Upstream.VSCodeVersion
	));

	Lines.push(format!(
		"Upstream.TauriVersion={}",
		Manifest.Upstream.TauriVersion
	));

	Lines.push(format!(
		"Upstream.ElectronVersion={}",
		Manifest.Upstream.ElectronVersion
	));

	Lines.push(format!(
		"Upstream.ElectronMSBuildID={}",
		Manifest.Upstream.ElectronMSBuildID
	));

	Lines.push(format!(
		"Upstream.NodeVersion={}",
		Manifest.Upstream.NodeVersion
	));

	Lines.push(format!(
		"Upstream.RustToolchain={}",
		Manifest.Upstream.RustToolchain
	));

	for Pin in Manifest.Crates {
		Lines.push(format!(
			"Crate.{}.{}={}",
			Pin.Section.As_Str(),
			Pin.Name,
			Pin.Version
		));
	}

	for Pin in Manifest.Extensions {
		Lines.push(format!(
			"Extension.{}={}@{}",
			Pin.Name, Pin.Version, Pin.SHA256
		));
	}

	for Pin in Manifest.Gitlinks {
		Lines.push(format!(
			"Gitlink.{}={}|{}|{}",
			Pin.Path, Pin.Revision, Pin.URL, Pin.Branch
		));
	}

	Lines.push(format!(
		"Package_Manager.PnpmVersion={}",
		Manifest.Package_Manager.PnpmVersion
	));

	Lines.push(format!(
		"Package_Manager.PnpmIntegrity={}",
		Manifest.Package_Manager.PnpmIntegrity
	));

	Lines.push(format!(
		"Package_Manager.TauriCLI={}",
		Manifest.Package_Manager.TauriCLI
	));

	Lines.push(format!(
		"Package_Manager.LockfileVersion={}",
		Manifest.Package_Manager.LockfileVersion
	));

	for Override in Manifest.Package_Manager.Overrides {
		Lines.push(format!(
			"Package_Manager.Override.{}={}",
			Override.Name, Override.Version
		));
	}

	for Extension in Manifest.Package_Manager.Package_Extensions {
		Lines.push(format!(
			"Package_Manager.PackageExtension.{}.{}={}",
			Extension.Name, Extension.Dependency, Extension.Version
		));
	}

	Lines.join("\n") + "\n"
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn the_static_manifest_is_valid() {
		assert!(Validate(&Static()).is_ok());
	}

	#[test]
	fn a_duplicate_crate_pin_is_refused() {
		const DUPLICATE:&[Crate_Pin::Struct] = &[
			Crate_Pin::Struct {
				Name:"tauri",

				Version:"2.13.1",

				Section:Crate_Pin::Section::Workspace,
			},

			Crate_Pin::Struct {
				Name:"tauri",

				Version:"2.13.1",

				Section:Crate_Pin::Section::Workspace,
			},
		];

		let Mutated = Struct { Crates:DUPLICATE, ..Static() };

		assert!(Validate(&Mutated).is_err());
	}

	#[test]
	fn a_short_revision_is_refused() {
		let Mutated = Struct {
			Upstream:Upstream::Struct {
				VSCodeRevision:"abc",

				..Static().Upstream
			},

			..Static()
		};

		assert!(Validate(&Mutated).is_err());
	}
}

use std::collections::BTreeSet;

use crate::Dependency::{Crate_Pin, Extension, Gitlink, Package_Manager, Upstream};
