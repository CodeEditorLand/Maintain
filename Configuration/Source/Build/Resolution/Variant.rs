//! # Build::Resolution::Variant: resolve one shell variant at build time
//!
//! ## Contract
//!
//! - `Resolve(&Path, Option<&str>, Option<&str>, Option<&str>) ->
//!   Type<Resolution>`: accepts one shell variant name (or a `+`-joined flavor
//!   expression), maps it to its shell page, workbench entry, workbench flags
//!   and `.env.Land.*` flavor overlays, rejects mutually exclusive overlays,
//!   and resolves the tier table and flavor digest before any build starts.
//! - `MUST` accept exactly the ten shell names returned by
//!   `Build::Resolution::Route::Preset::Shells::Fn()` (reflected from the
//!   `Target/Knowledge.redb` `Upstream::RouteShell` rows, with the authored Sky
//!   `ShellTable` list as fallback); `Shells()`, `Presets` and
//!   `Route_Of(Shell)` are owned by `Build::Resolution::Route` and only
//!   re-exposed here, and `Apply_Shell` writes `LandRoute` alongside the
//!   canonical `Variant`/`Pack`/`Boot`/flags.
//! - `Route_Env(Name) -> Result<Vec<(&'static str, String)>, String>`: resolves
//!   a `Pages --Variant` value to the Route record env for Sky's astro build: a
//!   Wind route id (`R1`..`R50`) or preset becomes `LandRoute=<record>`, a
//!   shell name becomes `LandRoute=<Route_Of(Shell)>` + `Variant=<canonical>`
//!   (`Route_Of` reads the reflected `Upstream::RouteShell` `RouteID`), empty
//!   stays empty, and anything else is refused naming the known shells, routes
//!   and presets.
//! - `MUST` reject `RustOnly`, `NodeFirst` and `Full` selected together.
//! - `MUST` print the resolved shell, workbench entry, tier table and flavor
//!   digest so a build has one auditable answer.
//!
//! ## Limits
//!
//! - Does not compile or bundle; it resolves the inputs the build consumes.
//! - Reads the `.env.Land*` files through
//!   `CodegenProduct::Product::Environment` and then applies only the flavor
//!   overlay files named by the resolution.
//! - Does not infer a shell from a workbench flag when no variant is named.

pub mod Route;

pub mod Flavor;

pub mod Resolution;

pub mod Overlay;

pub mod Shell;
