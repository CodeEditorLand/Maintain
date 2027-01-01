# Manual text sources

This directory holds the authored text for the generated build manual. The
generator is `Maintain Manual`; the page renderer is
`Element/Maintain/Manual/Source/Render.rs`. The generated output lives under
`Documentation/Manual/` and must not be edited by hand.

## Layout

```text
Text/
  Index.md.template              # Documentation/Manual/README.md
  Profiles.md.template           # Documentation/Manual/Profiles/README.md
  Flavors.md.template            # Documentation/Manual/Flavors/README.md
  Shells.md.template             # Documentation/Manual/Shells/README.md
  Presets.md.template            # Documentation/Manual/Presets.md
  Reactor.md.template            # Documentation/Manual/Reactor.md
  Profiles/<profile>.md.template # one page per route profile
  Flavors/<Flavor>.md.template   # one page per flavor, including Default
  Shells/<slug>.md.template      # one page per shell variant
```

A file is keyed by its path relative to this directory without the
`.md.template` suffix: `Profiles/debug-bundled.md.template` is key
`Profiles/debug-bundled`. If a build has no file yet, `Defaults.rs` supplies the
fallback layout so the build still generates. `Manual::Catalog` loads every file
here at generation time, so adding a new profile/flavor/shell source needs no
Rust change. `Reactor.md.template` is the authored core reference; it is keyed
as `Reactor` and rendered alongside the flavor page
`Flavors/Reactor.md.template`.

## Syntax

Variables use the same `{{Name}}` form as the other [`Maintain`][Maintain] 💪🏻
templates:

```markdown
# {{Title}}

{{Icon}}

{{Notice}}

## When to use this build

Custom prose for this build.

{{Tables}}

{{BuildCommands}}

{{Launch}}

{{Related}}
```

A variable is replaced with a Markdown block or a scalar value. Unknown and
unclosed variables are refused with the page key and variable name. Values are
not expanded recursively.

## Common variables

| Variable  | Meaning                                                      |
| --------- | ------------------------------------------------------------ |
| `Title`   | Page title, including backticks for build names              |
| `Icon`    | The resolved icon rendered as a sized `<img>`                |
| `Notice`  | The generated-page blockquote                                |
| `Nav`     | The manual navigation line                                   |
| `Lead`    | The generated header line for this page                      |
| `Summary` | A generated one-line summary for this build                  |
| `Tables`  | All generated tables for the page, joined as Markdown blocks |
| `Related` | Related-page bullets and the shared documentation links      |

## Profile variables

`Profiles/<name>.md.template` receives the common variables plus:

| Variable                               | Meaning                                                   |
| -------------------------------------- | --------------------------------------------------------- |
| `Profile`, `ProfileCode`               | Profile name, plain and code-formatted                    |
| `Preset`, `PresetCode`, `PresetLink`   | Preset name, code-formatted and linked                    |
| `Variant`, `VariantCode`, `ShellLink`  | Shell variant, code-formatted and linked                  |
| `IconKey`, `IconLabel`                 | Icon variant key and label                                |
| `DefaultFlavor`, `DefaultFlavorLinks`  | Shell default flavor list, plain and linked               |
| `CargoProfile`, `CargoProfileCode`     | Cargo profile name, plain and code-formatted              |
| `CargoFeatures`                        | Cargo feature list                                        |
| `LandRoute`, `LandRouteCode`           | [`Wind`][Wind] 🍃 route id                                |
| `Product`, `ProductCode`               | [`Rest`][Rest] ⛱️ product name                              |
| `Pack`, `PackCode`, `Boot`, `BootCode` | Route pack and boot flags                                 |
| `AtAGlanceTable`                       | Route property table                                      |
| `DimensionsTable`                      | Shell/workbench/extension-host/transport/compile table    |
| `OperatingConditions`                  | Generated operating-conditions prose                      |
| `RoutingTiersTable`                    | Resolved `Tier*` table                                    |
| `BuildSwitchesTable`                   | Resolved build-switch table                               |
| `Tables`                               | At-a-glance, dimensions, routing tiers and build switches |
| `BuildCommands`                        | Full build, inspect, Cargo-only build and check commands  |
| `Launch`                               | Launch-surface prose for this route                       |
| `Related`                              | Related pages and documentation links                     |

## Flavor variables

`Flavors/<Name>.md.template` receives the common variables plus:

| Variable                              | Meaning                                           |
| ------------------------------------- | ------------------------------------------------- |
| `Flavor`, `FlavorCode`                | Flavor name, plain and code-formatted             |
| `Overlay`, `OverlayFile`              | Overlay file or `none (no overlay)`               |
| `IconKey`, `IconLabel`                | Icon variant key and label                        |
| `Summary`                             | Generated flavor summary                          |
| `DefaultShells`, `DefaultShellsCount` | Linked shells and count                           |
| `ProfilesCount`                       | Profiles whose shell default includes this flavor |
| `OverlayValues`                       | Overlay key/value table or the no-overlay note    |
| `RoutingTiersTable`                   | Resolved `Tier*` table                            |
| `Tables`                              | Overlay values and routing tiers                  |
| `SelectCommands`, `SelectNote`        | Selection commands and exclusivity note           |
| `OperatingBehavior`                   | Generated operating-behavior prose                |
| `ReactorCompatibility`                | How the Reactor feature overlay composes with it  |
| `DefaultShellList`                    | Bulleted shells that default to this flavor       |
| `ProfilesUsingFlavor`                 | Bulleted profiles whose shell default includes it |
| `Related`                             | Related pages and documentation links             |

## Shell variables

`Shells/<slug>.md.template` receives the common variables plus:

| Variable                                 | Meaning                                  |
| ---------------------------------------- | ---------------------------------------- |
| `Shell`, `ShellCode`, `Slug`, `SlugCode` | Shell name and page slug                 |
| `IconKey`, `IconLabel`                   | Icon variant key and label               |
| `Summary`                                | Generated shell summary                  |
| `DefaultFlavor`, `DefaultFlavorLinks`    | Shell default flavor list                |
| `ShellPage`, `ShellPageCode`             | Shell page source path                   |
| `WorkbenchEntry`, `WorkbenchEntryCode`   | Workbench entry source path              |
| `Pack`, `PackCode`, `Boot`, `BootCode`   | Default pack and boot values             |
| `LandRoute`, `LandRouteCode`             | Default [`Wind`][Wind] 🍃 route id       |
| `ProfilesCount`                          | Profiles that select this shell variant  |
| `AtAGlanceTable`                         | Shell property table                     |
| `RoutingTiersTable`                      | Resolved `Tier*` table                   |
| `Tables`                                 | At-a-glance and routing tiers            |
| `OperatingBehavior`                      | Generated shell operating-behavior prose |
| `BuildCommands`                          | `--Variant` and flavor/profile examples  |
| `ProfilesUsingShell`                     | Bulleted profiles using this shell       |
| `Related`                                | Related pages and documentation links    |

## Reactor and Proactor variables

`Reactor.md.template` receives the common variables plus:

| Variable                    | Meaning                                                      |
| --------------------------- | ------------------------------------------------------------ |
| `Lead`, `Summary`           | Generated introduction and resolved icon/overlay summary     |
| `ReactorAccent`             | Code-formatted accent of the Reactor icon                    |
| `ReactorOverlay`            | Code-formatted flavor overlay file (`.env.Land.Reactor`)     |
| `ReactorFlavorLink`         | Link to the generated Reactor flavor page                    |
| `ReactorIconLegend`         | Icon table for the Reactor identity                          |
| `ReactorCompatibilityTable` | Reactor-enabled selection and resolved icon per base variant |
| `ReactorBuildCommands`      | Feature-overlay and direct-Cargo opt-in build commands       |
| `Related`                   | Related manual pages and shared documentation links          |

## Index and category variables

The index, category and preset pages receive the common variables plus the
blocks they need:

| Page       | Extra variables                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Index`    | `Counts`, `DimensionsTable`, `DimensionsProse`, `ReactorSummary`, `ReactorLink`, `QuickStart`, `QuickStartProse`, `IconLegendProse`, `IconLegendTable`, `ProfilesProse`, `ProfilesNote`, `ProfilesLink`, `ProfilesTable`, `FlavorsProse`, `FlavorsLink`, `FlavorsTable`, `ShellsProse`, `ShellsLink`, `ShellsTable`, `PresetsProse`, `PresetsLink`, `PresetsTable`, `PackagedBuildsProse`, `PackagedLayout`, `PackagedLaunch`, `Tables` |
| `Profiles` | `Note`, `ProfilesTable`, `Tables`                                                                                                                                                                                                                                                                                                                                                                                                       |
| `Flavors`  | `FlavorsTable`, `Tables`                                                                                                                                                                                                                                                                                                                                                                                                                |
| `Shells`   | `ShellsTable`, `Tables`                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `Presets`  | `PresetsTable`, `Tables`                                                                                                                                                                                                                                                                                                                                                                                                                |

`Tables` on the index combines the dimensions, icon legend, profile, flavor,
shell and preset tables. The individual table variables remain available when a
template needs a specific one. The icon legend's Source column names the
Land-local SVG each identity renders from; the Reactor identity uses
`Element/Mountain/app-icon-reactor.svg`.

## Generation and checks

```sh
# write the manual and its icons
cargo run -p Maintain -- Manual

# verify the checked-in manual is current
cargo run -p Maintain -- Manual --Check

# show the plan without writing
cargo run -p Maintain -- Manual --DryRun
```

The generated pages are rendered through Topcoat after variable substitution.
Editing a generated page is a bug: edit the matching source here and regenerate.

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
