//! # ToolsCore::PruneIncremental: the one owner of target cache cleanup
//!
//! ## Contract
//!
//! - Dry run by default: reports stale entries and removes nothing.
//! - `Incremental` (the `Maintain Clean` default) deletes every session beyond
//!   the newest `--Keep` (default 1, clamped to at least 1) per crate per
//!   target profile under `<TargetDir>/<profile>/incremental`. There is no
//!   per-invocation deletion cap; the display list is capped, the deletion set
//!   is not.
//! - `Temp` deletes entries directly under `<TargetDir>/tmp` (Cargo's shared
//!   temporary directory); the `tmp` directory itself is left in place.
//! - `Cache` deletes `<TargetDir>/build-reactor`, the rebuildable Land cache
//!   (frontend, bundle and registry caches). Build artifacts under
//!   `<TargetDir>/<profile>/build`, `.turbo`, packages and sources are never
//!   touched.
//! - `All` runs the three scopes above. `--Profile` restricts incremental
//!   scanning to one target profile and is refused for `Temp`, `Cache` and
//!   `All`.
//! - `--Budget <bytes>` treats the whole `<TargetDir>` footprint as a ceiling:
//!   only the largest eligible candidates needed to bring the projected
//!   footprint to the budget are selected. Keep rules still win; a budget that
//!   cannot be met without deleting a kept session reports `budgetMet:false`.
//! - `--Apply` performs the planned removals; `--Force` bypasses the active
//!   build guard; `--JSON` prints one machine-readable report
//!   (`land.maintain-clean/v1`).
//! - Refuses while cargo/rustc/Maintain/Rest processes are running (exit 2)
//!   unless `--Force` is passed. The current process is excluded from the probe
//!   so `Maintain Clean` does not refuse on itself.
//! - Deletion is two-phase and safe: the candidate path is re-validated, the
//!   parent must be the expected `incremental/`, `tmp/` or Target directory,
//!   symlinks/reparse points are skipped, the entry is atomically renamed into
//!   `<TargetDir>/.land-clean-trash/run-<pid>-<nanos>/`, then removed there. A
//!   failed rename leaves the original untouched; a failed trash cleanup is
//!   reported and retried by the next `--Apply`.
//! - Active-process detection is re-run immediately before the first rename
//!   when `--Apply` is used without `--Force`.
//!
//! ## Limits
//!
//! - Process detection uses `tasklist` on Windows and `ps` elsewhere; an
//!   unavailable process lister is treated as no active build (same as the
//!   previous pruner). A process that starts after the pre-delete re-check can
//!   still race a deletion; run only while no build is active.
//! - Only `cargo`, `rustc`, `Maintain` and `Rest` are watched; linker, Tauri,
//!   Node or package-manager helper processes are not probed.
//! - `--TargetDir` resolves relative to the Land root, defaulting to `Target`.
//! - `Session` is internal incremental-scan state for one discovered session
//!   directory (full path, name, mtime, mode); not a domain row or Container
//!   body. The typed rows are `Options`, `Candidate`, `SectionReport` and
//!   `Report`.
//! - `--Keep` is per crate, per profile, and the newest session per crate is
//!   always kept even when `--Keep 0` is passed.
//! - `--Budget` measures the whole target directory even when `--Profile`
//!   restricts incremental candidates; budget can therefore remain unmet when
//!   other profiles or build artifacts dominate.
//! - `LAND_BUILD_GC` opt-in hook around `Maintain Build`: unset/`off`/`0` means
//!   no automatic cleanup; `dry-run`/`dryrun`/`report` reports before and
//!   after; `1`/`on`/`true`/`yes`/`apply`/`both` runs incremental GC with
//!   `--Apply --Keep ${LAND_BUILD_GC_KEEP:-1}` before and after a real profile
//!   build. Unknown values stay off. Hook failures are reported and never fail
//!   the build.
//!
//! Because: Cargo never garbage-collects sessions of other feature/metadata
//! hashes, and one `LibraryMountain-*` session can be several GiB. The only
//! CLI surface is `Maintain Clean`, which runs `Execute` over this engine.

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};
//!
//! ## Hierarchy
//!
//! - Const leaves: Schema_Tag, Session_Pattern, Trash_Directory, Display_Limit (privately `pub(super)`).
//! - Row modules: Options, Candidate, SectionReport, Report (Struct/Kind/Type/Validate/As_Container); Scope (enum + selection impl); Gc_Mode (Build_Gc_Mode enum); Session (internal struct).
//! - Function leaves one per former function, including cfg-exclusive ActiveProcesses (both copies in one leaf).

pub mod Schema_Tag;

pub mod Session_Pattern;

pub mod Trash_Directory;

pub mod Display_Limit;

pub mod Scope;

pub mod Options;

pub mod Candidate;

pub mod SectionReport;

pub mod Report;

pub mod Parse_Bytes;

pub mod Run_Report;

pub mod Run_With_Probe;

pub mod Execute;

pub mod Render_JSON;

pub mod Gc_Mode;

pub mod Build_Gc_Mode_From_Value;

pub mod Build_Gc_Mode;

pub mod Run_Build_Gc;

pub mod Base_Report;

pub mod Resolve_Target;

pub mod Validate_Profile;

pub mod Refusal_Message;

pub mod Sorted_Unique;

pub mod Empty_Message;

pub mod Select_Candidates;

pub mod Scan_Incremental;

pub mod Scan_Temp;

pub mod Scan_Cache;

pub mod Remove_Candidate;

pub mod Remove_Path;

pub mod Is_Real_Dir;

pub mod Mtime_Ms;

pub mod MiB;

pub mod DirBytes;

pub mod Session;

pub mod Summarize;

pub mod Scope_Summary;

pub mod Print_Report;

pub mod ActiveProcesses;

pub mod Parse_Windows_Tasklist;

pub mod Parse_Ps;

#[cfg(test)]
mod Tests;
