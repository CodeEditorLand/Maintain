//! # Build::Resolution::Route: Maintain Build profiles and overlays mapped onto the single Route record
//!
//! ## Contract
//!
//! - Projects the single Route record owned by `Common::Domain::Route`
//!   (`Routes` 52 descriptor rows: 50 numbered `R1`..`R50` plus the two `R24`
//!   variants, and 35 named rows derived from the unified 37-row
//!   `Presets::Rows::Const` table with the two `Extra_Presets` (25 `All_Presets`),
//!   `Profiles` 47, `Overlays` 18) through typed constants;
//!   nothing is parsed from Rust source text at runtime and no table is copied
//!   or discarded here.
//! - `For_Profile(LandRoot, Profile) -> Option<Route_Row>`: maps every profile
//!   (existing and route profiles) through its preset to a Route/Variant row:
//!   `LandRoute` (representative Wind route id `R1`..`R50`), `Variant` (Sky
//!   shell variant), `Pack`/`Boot` (bundled packs), `Rest` (`Product` flavour)
//!   and `Overlays` (the `.env.Land.*` overlays the profile loads).
//! - `For_Overlay(LandRoot, Overlay) -> Option<Overlay_Row>`: maps every
//!   `.env.Land.*` overlay to its implied preset row (`Bundled` -> Bundled) or
//!   a tier-only row (`Preset: None`) - every overlay is preserved.
//! - `Environment_Pairs(&Route_Row)` returns the env the build receives:
//!   `LandRoute`, `LandPreset`, `Variant`, `Pack`, `Boot`, `Product`.
//! - `Output::Features` returns the real Cargo route gates a preset selects
//!   (plus `DevLog` for debug route profiles); the build script uses it only as
//!   a fallback when no real route feature is active.
//! - `Preset_Wind_Route(Preset)` reads the representative Wind route id from
//!   `Common::Domain::Route::Routes::Representative_Of::Fn` (unknown names fall
//!   back to `R3`); the 23-row mapping lives once in the canonical owner.
//! - `Shells()`/`Route_Of(Shell)`: read the reflected route shell rows
//!   (`Store::Upstream::RouteShell`, rows of `Common::RouteShell::Row::Row`
//!   with `Origin`) from the typed `Target/Knowledge.redb` store at runtime,
//!   locating the store from the cwd (`../Target/Knowledge.redb`,
//!   `Target/Knowledge.redb`, `../../Target/Knowledge.redb`) through one
//!   `OnceLock` cache in `Shell::Route_Shell_Fact`. No JSON fact file is read.
//!   `Shells()` returns the ten fact `Variant`s; `Route_Of(Shell)` looks up the
//!   row by `Variant` and returns its `RouteID` (e.g. Browser R1, Mountain R3,
//!   Node R33). When the store is absent, unreadable or empty, the one
//!   canonical fallback table `Common::Domain::RouteShell::Table` is used and
//!   one warning is printed. `Build::Resolution::Variant` re-exposes these
//!   names and declares none of its own.
//! - `Presets::List()`: the Wind route preset names derive from
//!   `Common::Domain::Route::Routes::All_Presets::Fn()` (the 23 `Presets::Const::Const`
//!   rows plus `Extra_Presets` `Legacy`/`Offline`), sorted by name; no
//!   TypeScript source is parsed at runtime and no fallback list is kept.
//! - Bundled profiles (`*-bundled`) carry `Boot=true` and the pack of their
//!   layout (`electron`/`browser`/`workbench`); `debug-bundled-all` carries all
//!   four packs.
//! - `MUST` refuse an unknown profile/overlay naming the known names.
//!
//! ## Limits
//!
//! - Projects the declared tuple tables of `Common::Domain::Route`; it does not
//!   compile Mountain.
//! - Does not read `.env.Land*` files; overlays are names mapped to rows, the
//!   env merge stays in `Build::Resolution::Variant`/`Configuration`.

pub mod Table;

pub mod Parse;

pub mod Shell;

pub mod Preset;

pub mod Profile;

pub mod Overlay;

pub mod Output;
