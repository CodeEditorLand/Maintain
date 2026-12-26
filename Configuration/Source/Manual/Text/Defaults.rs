//! # Manual::Text::Defaults: fallback page layouts for builds without authored text

/// The fallback page layout for one page key.
pub fn Fn(Key:&str) -> &'static str {
	match Key {
		"Index" => INDEX,

		"Profiles" => PROFILES_INDEX,

		"Flavors" => FLAVORS_INDEX,

		"Shells" => SHELLS_INDEX,

		"Presets" => PRESETS,

		"Reactor" => REACTOR,

		Key if Key.starts_with("Profiles/") => PROFILE,

		Key if Key.starts_with("Flavors/") => FLAVOR,

		Key if Key.starts_with("Shells/") => SHELL,

		_ => FALLBACK,
	}
}

const INDEX:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Counts}}

## Build dimensions

{{DimensionsTable}}

{{DimensionsProse}}

## Reactor and Proactor cores

{{ReactorSummary}}

{{ReactorLink}}

## Quick start

{{QuickStart}}

{{QuickStartProse}}

## Icon variants

{{IconLegendProse}}

{{IconLegendTable}}

## Build profiles

{{ProfilesProse}}

{{ProfilesNote}}

{{ProfilesLink}}

{{ProfilesTable}}

## Flavors

{{FlavorsProse}}

{{FlavorsLink}}

{{FlavorsTable}}

## Shell variants

{{ShellsProse}}

{{ShellsLink}}

{{ShellsTable}}

## Route presets

{{PresetsProse}}

{{PresetsLink}}

## Packaged builds

{{PackagedBuildsProse}}

{{PackagedLayout}}

{{PackagedLaunch}}

{{Related}}
"##;

const PROFILES_INDEX:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Note}}

{{Tables}}

{{Related}}
"##;

const FLAVORS_INDEX:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;

const SHELLS_INDEX:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;

const PRESETS:&str = r##"# {{Title}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;

const REACTOR:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Summary}}

{{ReactorIconLegend}}

## How to select it

{{ReactorBuildCommands}}

{{Related}}
"##;

const PROFILE:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

## Build and launch

{{BuildCommands}}

{{Launch}}

{{Related}}
"##;

const FLAVOR:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Summary}}

{{Tables}}

## How to select it

{{SelectCommands}}

{{SelectNote}}

## Operating behavior

{{OperatingBehavior}}

## Shells that default to this flavor

{{DefaultShellList}}

## Profiles whose shell default includes this flavor

{{ProfilesUsingFlavor}}

{{Related}}
"##;

const SHELL:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Summary}}

{{Tables}}

## Operating behavior

{{OperatingBehavior}}

## Build

{{BuildCommands}}

## Profiles using this shell variant

{{ProfilesUsingShell}}

{{Related}}
"##;

const FALLBACK:&str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;
