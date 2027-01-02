//! # Manual::Render::Describe_Profile: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Describe_Profile` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Catalog: &Catalog, Profile: &Profile) -> Vec<String> {
	let mut Parts: Vec<String> = Vec::new();

	Parts.push(format!(
		"This profile selects the **{}** preset: {}.",
		Profile.Preset,
		Describe_Dimensions(&Profile.Dimensions)
	));

	Parts.push(Shell_Behavior(&Profile.Dimensions.Shell));

	Parts.push(Workbench_Behavior(&Profile.Dimensions.Workbench));

	Parts.push(ExtensionHost_Behavior(&Profile.Dimensions.ExtensionHost));

	Parts.push(Transport_Behavior(&Profile.Dimensions.Transport));

	Parts.push(Compile_Behavior(&Profile.Dimensions.Compile));

	Parts.push(format!(
		"The resolved environment sets `NODE_ENV={}`, `RUST_LOG={}`, `Compile={}`, `Debug={}`, `TierIPC={}`, `TierExtensionHost={}`, `TierWebSocket={}`, and `TierRemoteProcedureCall={}`. `Pack={}` and `Boot={}`.",

		Env_Value(&Profile.Environment, "NODE_ENV"),

		Env_Value(&Profile.Environment, "RUST_LOG"),

		Env_Value(&Profile.Environment, "Compile"),

		Env_Value(&Profile.Environment, "Debug"),

		Env_Value(&Profile.Environment, "TierIPC"),

		Env_Value(&Profile.Environment, "TierExtensionHost"),

		Env_Value(&Profile.Environment, "TierWebSocket"),

		Env_Value(&Profile.Environment, "TierRemoteProcedureCall"),

		Env_Value(&Profile.Environment, "Pack"),

		Env_Value(&Profile.Environment, "Boot")
	));

	if Profile.Boot {
		Parts.push(String::from(
			"`Boot=true` means the shell loads the bundled workbench directly when `Pack` contains the active variant. The icon and the effective boot path come from this Route record, even when the shell has a different default flavor.",
		));
	}

	Parts.push(format!(
		"The shell's default flavor list is {}. It applies when you build through `--Variant` without `--Flavor`; this profile-only build uses the resolved environment in the tables below. The icon is **{}** (`{}`).",

		Join_Flavor_Plain(&Profile.DefaultFlavor),

		Icon_Label(Catalog, &Profile.IconKey),

		Profile.IconKey
	));

	Parts
}


use crate::Model::{Catalog, Profile};

use super::Describe_Dimensions::Fn as Describe_Dimensions;
use super::Shell_Behavior::Fn as Shell_Behavior;
use super::Workbench_Behavior::Fn as Workbench_Behavior;
use super::ExtensionHost_Behavior::Fn as ExtensionHost_Behavior;
use super::Transport_Behavior::Fn as Transport_Behavior;
use super::Compile_Behavior::Fn as Compile_Behavior;
use super::Join_Flavor_Plain::Fn as Join_Flavor_Plain;
use super::Icon_Label::Fn as Icon_Label;
use super::Env_Value::Fn as Env_Value;
