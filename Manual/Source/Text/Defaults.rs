//! # Manual::Text::Defaults: fallback page layouts for builds without authored text

/// The fallback page layout for one page key.
pub fn Fn(Key: &str) -> &'static str {
	match Key {
		"Index" => {
			let Eliminated: &str = r##"# {{Title}}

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
			Eliminated
		},

		"Profiles" => {
			let Eliminated: &str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Note}}

{{Tables}}

{{Related}}
"##;
			Eliminated
		},

		"Flavors" => {
			let Eliminated: &str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;
			Eliminated
		},

		"Shells" => {
			let Eliminated: &str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;
			Eliminated
		},

		"Presets" => {
			let Eliminated: &str = r##"# {{Title}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;
			Eliminated
		},

		"Reactor" => {
			let Eliminated: &str = r##"# {{Title}}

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
			Eliminated
		},

		Key if Key.starts_with("Profiles/") => {
			let Eliminated: &str = r##"# {{Title}}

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
			Eliminated
		},

		Key if Key.starts_with("Flavors/") => {
			let Eliminated: &str = r##"# {{Title}}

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
			Eliminated
		},

		Key if Key.starts_with("Shells/") => {
			let Eliminated: &str = r##"# {{Title}}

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
			Eliminated
		},

		_ => {
			let Eliminated: &str = r##"# {{Title}}

{{Icon}}

{{Notice}}

{{Nav}}

{{Lead}}

{{Tables}}

{{Related}}
"##;
			Eliminated
		},
	}
}
