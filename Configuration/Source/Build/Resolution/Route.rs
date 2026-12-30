//! # Build::Resolution::Route: Maintain Build profiles and overlays mapped onto the single Route record
//!
//! ## Contract
//!
//! - Reads the single Route record owned by
//!   `Element/Mountain/Configuration/Source/Route.rs` (`PRESETS` 23, `PROFILES`
//!   39, `OVERLAYS` 13) - nothing is copied or discarded here; a parse failure
//!   is `Enum::Refused` naming the file/table.
//! - `For_Profile(LandRoot, Profile) -> Option<Route_Row>`: maps every profile
//!   (existing and route profiles) through its preset to a Route/Variant row:
//!   `LandRoute` (representative Wind route id `R1`..`R43`), `Variant` (Sky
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
//! - `Preset_Wind_Route(Preset)` maps Mountain's 23 presets to Wind route ids
//!   (`Bundled` R14, `Electron` R7, `Embedded` R30, `Grove` R6, `GroveWeb` R18,
//!   `Headless` R33, `IPC` R5, `Minimal` R31, `Remote` R12, `Server` R2,
//!   `ServerBrowser` R1, `ServerNode` R33, `Sidecar` R3, `Sky` R25, `Static`
//!   R4, `Worker` R10, `WorkerBrowser` R23, `HeadlessWorker` R34; unknown names
//!   fall back to R3).
//! - `Shells()`/`Route_Of(Shell)`: read the reflected route shell rows
//!   (`Store::Upstream::RouteShell`, rows of `Common::RouteShell::Row::Row`
//!   with `Origin`) from the typed `Target/Knowledge.redb` store at runtime,
//!   locating the store from the cwd (`../Target/Knowledge.redb`,
//!   `Target/Knowledge.redb`, `../../Target/Knowledge.redb`) through a
//!   `OnceLock` cache. No JSON fact file is read. `Shells()` returns the ten
//!   fact `Variant`s; `Route_Of(Shell)` looks up the row by `Variant` and
//!   returns its `RouteID` (e.g. Browser R1, Mountain R3, Node R33). The
//!   authored lists below are fallback only: when the store is absent,
//!   unreadable or the table is empty the authored shell list and mapping are
//!   used and one warning is printed. `Build::Resolution::Variant` re-exposes
//!   these names and declares none of its own.
//! - `Presets::List()`: the Wind route preset names are read from Wind's
//!   `RoutePresets.ts` (`Element/Wind/Source/Configuration/Route/Value/
//!   RoutePresets.ts`), which carries presets Mountain's `PRESETS` omits
//!   (`Legacy`, `Offline`); the authored `Presets::Const` list is the fallback
//!   when that source cannot be read.
//! - Bundled profiles (`*-bundled`) carry `Boot=true` and the pack of their
//!   layout (`electron`/`browser`/`workbench`); `debug-bundled-all` carries all
//!   four packs.
//! - `EXTRA_PROFILES` also preserves Wind's `release-server`, `release-sidecar`
//!   and `release-minimal` (in Wind `Profiles`, not in Mountain `PROFILES`).
//! - `MUST` refuse an unknown profile/overlay naming the known names.
//!
//! ## Limits
//!
//! - Parses the declared tuple tables of `Route.rs` (string tuples and
//!   `Some("X")`/`None`); it does not compile Mountain.
//! - Does not read `.env.Land*` files; overlays are names mapped to rows, the
//!   env merge stays in `Build::Resolution::Variant`/`Configuration`.

pub mod Table;

pub mod Parse;

pub mod Shell;

pub mod Preset;

pub mod Profile;

pub mod Overlay;

pub mod Output;
