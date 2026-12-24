//! # Knowledge::Pages: build Sky and publish its Pages artefact
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot, Store, Variant) -> Result<String, String>`: reads the
//!   `Rest/Tree` digest with `Knowledge::Ask::One`, checks
//!   `Store::Runtime::Poll::Fn` readiness, resolves `Variant` through
//!   `Build::Resolution::Variant::Route::Route_Env::Fn` into the Route record
//!   env (`LandRoute` for a
//!   Wind route id/preset or the shell's representative route, plus the
//!   canonical `Variant` for a shell name; unknown values refused naming the
//!   known shells/routes/presets), runs `pnpm exec astro build` in
//!   `Element/Sky` into a per-builder staging tree (`Target.next.<pid>`) with
//!   `NODE_OPTIONS`, `Increment`, the provider's `__INCREMENT__`, the Route env
//!   and optional `MaintainBinary`, swaps the staging tree into `Target` on
//!   success, publishes `Sky/Pages`, records the producer edge, and returns a
//!   `pages ...` summary.
//! - `MUST` refuse an absent `Rest/Tree` artefact (mechanism: `Result` from
//!   `Ask::One`) and a tree that is not closed (mechanism: `Result`/guard);
//!   `MUST` refuse a missing `Element/Rest/Target/Microsoft/VSCode/out/vs`
//!   before the build in every case, including the store-absent path.
//! - `MUST` refuse a build that cannot run or exits non-zero (mechanism:
//!   `Result`), and a publish failure (mechanism: `Result` from
//!   `Store::Runtime::Publish::Fn`).
//! - `MUST` record the `ProducedBy` edge only when the current executable path
//!   is non-empty (mechanism: `match SelfBinary.is_empty()`).
//!
//! ## Limits
//!
//! - Depends on `pnpm` and the Sky package; it does not build Sky itself.
//! - If the current executable path cannot be resolved, `SelfBinary` is empty
//!   and both `MaintainBinary` and the producer edge are omitted.
//! - Builds into `Target.next.<pid>` and swaps it into `Target` only after the
//!   build exits 0: Astro empties its outDir before writing, so an in-place
//!   build takes the served frontend offline for the whole build. The pid in
//!   the staging name keeps a live watch and a `Maintain Build` from colliding
//!   when both run `Maintain Pages`. A failed build leaves the previous
//!   `Target` tree in place.
//!
//! Schema index: `Pages` declares its three leaves.

#[path = "Pages/Fn.rs"]
pub mod Fn;

#[path = "Pages/Locked.rs"]
pub mod Locked;

#[path = "Pages/Retry.rs"]
pub mod Retry;
