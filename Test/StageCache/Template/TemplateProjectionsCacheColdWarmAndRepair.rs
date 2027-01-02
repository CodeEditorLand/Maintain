//! # Test::StageCache::Template::TemplateProjectionsCacheColdWarmAndRepair: Template projections cache cold/warm and repair deleted or tampered outputs.

/// Template projections cache cold/warm and repair deleted or tampered outputs.
#[test]
fn TemplateProjectionsCacheColdWarmAndRepair() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("template-projections");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let NPMrc = Root.join(".npmrc");

	assert_eq!(
		::TemplateCore::NPMrc::Write::Fn(Root, false).expect("cold npmrc"),
		true
	);

	let NPMrc_Bytes = std::fs::read(&NPMrc).expect("npmrc bytes");

	let NPMrc_Modified = Modified(&NPMrc);

	assert_eq!(
		::TemplateCore::NPMrc::Write::Fn(Root, false).expect("warm npmrc"),
		false
	);

	assert_eq!(Modified(&NPMrc), NPMrc_Modified);

	std::fs::remove_file(&NPMrc).expect("remove npmrc");

	assert_eq!(
		::TemplateCore::NPMrc::Write::Fn(Root, false).expect("restored npmrc"),
		true
	);

	assert_eq!(
		std::fs::read(&NPMrc).expect("restored npmrc bytes"),
		NPMrc_Bytes
	);

	let Cargo_Config = Root.join(".cargo/config.toml");

	assert_eq!(
		::TemplateCore::CargoConfig::Project::Write::Fn(Root, false)
			.expect("cold cargo config"),
		true
	);

	let Cargo_Bytes = std::fs::read(&Cargo_Config).expect("cargo config bytes");

	assert_eq!(
		::TemplateCore::CargoConfig::Project::Write::Fn(Root, false)
			.expect("warm cargo config"),
		false
	);

	std::fs::remove_file(&Cargo_Config).expect("remove cargo config");

	assert_eq!(
		::TemplateCore::CargoConfig::Project::Write::Fn(Root, false)
			.expect("restored cargo config"),
		true
	);

	assert_eq!(
		std::fs::read(&Cargo_Config).expect("restored cargo config bytes"),
		Cargo_Bytes
	);

	let Tsconfig = Root.join("Element/Common/tsconfig.check.json");

	std::fs::write(&Tsconfig, "stale\n").expect("stale tsconfig");

	assert_eq!(
		::TemplateCore::TsconfigCheck::Write::Fn(Root, false)
			.expect("cold tsconfig"),
		true
	);

	let Tsconfig_Bytes = std::fs::read(&Tsconfig).expect("tsconfig bytes");

	assert_eq!(
		::TemplateCore::TsconfigCheck::Write::Fn(Root, false)
			.expect("warm tsconfig"),
		false
	);

	std::fs::write(&Tsconfig, "stale\n").expect("tampered tsconfig");

	assert_eq!(
		::TemplateCore::TsconfigCheck::Write::Fn(Root, false)
			.expect("repaired tsconfig"),
		true
	);

	assert_eq!(
		std::fs::read(&Tsconfig).expect("repaired tsconfig bytes"),
		Tsconfig_Bytes
	);
}

use TestSupport::{
	Environment,
	Serial,
	Stage::{
		Capture,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Modified::Fn as Modified;
use crate::Support::Manual::Prepare_Manual_Root::Fn as Prepare_Manual_Root;
