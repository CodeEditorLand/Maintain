//! # Build::Driver::Export: the export runner's functional driver
//!
//! ## Contract
//!
//! - `Context`: inputs one export handler reads (profile, store path, the two
//!   pure rows, root, Rest binary, environment, configuration, build args).
//! - `Outcome`: one handler's digest, command, gate and receipt.
//! - `Handler`: `fn(&Context) -> Result<Outcome, String>`.
//! - `Handler_For(&str) -> Option<Handler>`: resolves the eight non-retire
//!   hooks `resolve`, `derive`, `compile`, `stage`, `build`, `package`,
//!   `verify` and `settle`, or returns `None`.
//! - `Run(&[Store::Workflow::Step::Type], &Context) ->
//!   (Vec<Store::Workflow::Step::Type>, Result<(), String>)`: folds the plan
//!   through `Store::Workflow::Procedure::Advance::Fn` in order, marking `Ran`
//!   on `Ok` and `Refused` plus a stop on `Err`.
//! - `Refresh_Derived(&Path) -> Result<(), String>`: refreshes `Cascade::Run`,
//!   `Key::Collect` and the derived boundaries when the store exists.
//! - `Refresh_Store(&Path) -> Result<(), String>`: refreshes derived tables and
//!   runs `Store::Build::Check::Run::Fn`; refuses on any diagnostic.
//! - `MUST` stop on the first refusal so later steps never claim to have run.
//! - Refuses an unknown hook by name (mechanism: `match` returns `None`, then
//!   `Run` returns `Err`).
//! - Refuses an absent bundle or server tree on `package` (mechanism:
//!   `M!(Guard(...))` returns `Err`).
//! - Refuses a `package` artefact that is not a non-empty directory (mechanism:
//!   `metadata`/`read_dir` before the digest).
//! - A Tauri profile built with `--no-bundle` packages its portable artefact:
//!   the host `Mountain` executable in the Cargo target directory (next to the
//!   copied resource map) must be a non-empty file and is digested. Configured
//!   distribution settings are still refused because no installer was produced;
//!   a build without `--no-bundle` keeps requiring the host bundle directory.
//! - Verifies the pre-existing distribution artefacts a configured
//!   `ConfigurationCore::Binary::{Sign,Notarize,Updater}` asks for on `package` and
//!   `verify`: the platform signature (`codesign --verify`, `signtool verify`
//!   or `gpg --verify`), the macOS notarization ticket (`xcrun stapler
//!   validate`) and the updater manifest structure (mechanism:
//!   `Verify_Distribution` returns `Err` naming the setting when the artefact
//!   cannot be verified). A setting for another host is refused naming that
//!   host rather than silently accepted; empty placeholder values are ignored
//!   so the shipped configuration still packages.
//! - A Windows signing configuration is active when either
//!   `binary.sign.windows.certificate` or `binary.sign.windows.thumbprint` is
//!   non-empty; a macOS notarization configuration is active when any of
//!   `apple_id`, `team_id`, `key_path`, `key_id` or `issuer` is non-empty.
//! - Refuses a non-zero `Rest server` exit or an unclosed `Rest/Tree` junction
//!   on `compile`, `stage` or the web `build` (mechanism: `match` and
//!   `Result`).
//! - Refuses a store with diagnostics on `verify` (mechanism: `Result` from
//!   `Refresh_Store`).
//! - Refuses `verify` when a configured distribution artefact cannot be
//!   verified on this host (mechanism: `Verify_Distribution` returns `Err`
//!   naming the setting before the store checks run).
//!
//! ## Limits
//!
//! - Does not own the plan, pure transitions or receipts;
//!   `Store::Workflow::Procedure` owns them.
//! - Does not sign, notarize or publish an update: signing is
//!   `Script::Release::Sign`, notarization is `Script::Release::Notarize` and
//!   the updater manifest/signatures are `Script::Release::Updater`; this hook
//!   only verifies what those scripts (or the release pipeline) already
//!   produced.
//! - Verifies only the host's own platform: a macOS signature or ticket is
//!   verified with `codesign`/`xcrun` on macOS, a Windows installer with
//!   `signtool` on Windows and a Linux package with `gpg` on Linux.
//! - Does not verify updater signatures cryptographically: it checks that the
//!   manifest exists, parses, carries a version and has a non-empty `url` and
//!   `signature` for every platform entry. `Script::Release::Updater` performs
//!   the structural minisign key-id check before writing the manifest; Tauri
//!   verifies the signature at install time.
//! - Does not inspect the produced artefact beyond path existence, the
//!   non-empty-directory or non-empty-executable check, the distribution
//!   verification and the digest.
//!
//! Cohesive mechanism: `Context`, `Outcome`, `Handler`, `Handler_For` and
//! `Run` share the hook table and fold that drive `Store::Workflow::Procedure`.

pub mod Contract;

pub mod Hook;

pub mod Bundle;

pub mod Distribution;

pub mod Store;

pub mod Pipeline;
