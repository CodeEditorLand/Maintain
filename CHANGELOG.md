# Changelog - [`Maintain`][Maintain] 💪🏻

[`Maintain`][Maintain] 💪🏻 is our build / CI / GritQL surface - the Rust-driven
scripts that compile [`Mountain`][Mountain] ⛰️, the sidecars, and the bundled VS
Code tree across the profile matrix. This file records what we built in our
voice, version by version. Format adapted from
[Keep a Changelog](https://keepachangelog.com/).

## [Unreleased] - Execution Speed

We took the fixed cost out of discovery. The manifests a pass sees are now found
by one pruned walk instead of a git index read and a worktree status pass per
repository.

### Improved

- **The build and run paths no longer carry a logging framework.**
  [`Maintain`][Maintain] 💪🏻 depended on `log` and `env_logger`, and initialised
  a global logger in three places (`Build/Log.rs`, `Run/Log.rs`,
  `Eliminate/Log.rs`) - so a message was visible only when a backend happened to
  be configured, and the build's own progress arrived on stderr with an
  `INFO [Module]` prefix. All 65 call sites are now `Report` records with their
  wording unchanged: progress is `note`/`changed`/`section`, completion is
  `done`, and a failure is `warn ... fail` on stderr where a reader looks for
  it. The three initialisers are gone, along with `Run/Log/Environment.rs` - a
  debug dump of the resolved environment that nothing called. `log` and
  `env_logger` are out of the manifest. `Scopes`, `List`, `Debug` and
  `Documentation Verify` remain byte-identical before and after; the run banner
  and the build's progress now print whether or not anything ever configured a
  logger.
- **A documentation render builds its trees at once.** `Documentation Render`
  ran one `cargo doc --no-deps` per Element in sequence, and each of those is a
  full dependency build in its own target directory - so thirteen trees cost
  thirteen builds back to back. The pass now dispatches them through
  `Pool::Within`, a new entry point beside `Pool::Async` that takes the worker
  count as an argument, because a `cargo doc` starts compiler processes of its
  own and the right bound is the core count divided by that fan-out rather than
  the core count. The workspace aggregate is kept alone and last: it is the
  union of the trees it would otherwise compile beside. A build's output is
  captured and printed as one block in plan order, because several builds cannot
  share one console. Measured 2026-12-15 on two trees with cold target
  directories, same machine and revision: 27.42 s serial (19.20 s + 8.22 s) →
  12.07 s with both in flight, **2.27x**. The bound shipped is 4; the measured
  pair is two-way.
- **The render's behaviour is unchanged, proved on a fixture.** Three fixture
  crates - two that build, one that does not - produce the same summary
  (`2 rendered, 1 failed`), the same per-tree state (six pages and a `_headers`
  each, none for the broken crate) and the same `warn` line as the serial pass.
  A failed tree is still a line and a count, never an abort.
- **A receipt digests its files on the pool.** `Receipt Write` read and digested
  every file of a tree in sequence; the per-file work is independent and the
  document is ordered by the sort after it, not by the iteration, so the reads
  now run on the rayon pool and a parallel receipt is byte-identical to a
  sequential one. Measured on `Element/Mountain/Source` (5.9 MB, 2026-12-15):
  0.06 s → 0.03 s warm, 2.07 s → 0.10 s on a cold cache. At 44 files it is a
  wash - the pool costs what the work costs - so this is a win only where a
  receipt is actually large.
- **Discovery is one walk, and it prunes.** `Policy::Scope::Discover` asked
  every repository for its index and then for a full worktree status, which
  opens each repository and stats every tracked file - a fixed cost paid by
  every verb that needs the scope (`Scopes`, `List`, `Debug`, `Update`,
  `Integration`). It now runs one ignore-aware crawl (`prun::Crawl` with
  `Respect::Ignore`) from the Land root, refusing an excluded directory at the
  entry itself so its subtree is never opened, and answering "is this a
  manifest" from the file name alone. Measured 2026-12-15, macOS 26.7.4, 10
  cores, release build, [`Maintain`][Maintain] 💪🏻 at `6e89424`, warm page cache,
  median of three runs (`/usr/bin/time -p`):
    - `Maintain Scopes` 1.55 s → 0.03 s over 34 manifests.
    - `Maintain List` 2.42 s → 0.03 s.
    - `Maintain Debug` 3.77 s → 1.94 s; the remainder is submodule mapping, not
      discovery. The stdout of `Scopes`, `List`, `Debug` and `Integration` is
      byte-identical before and after, so this is the same answer reached
      sooner.
- **A negative result, recorded so it is not re-tried.** `Repository::Status`
  was rewritten to take its untracked half from the same ignore-aware walk
  instead of libgit2's `recurse_untracked_dirs`. Measured against
  `Element/Mountain` it came out 0.08 s against 0.07 s: libgit2 already refuses
  an ignored directory at the entry, so there was no cost to remove. The rewrite
  was reverted rather than shipped without a pair.

## [v2.1] - Full Workbench Lift (April 2026)

We taught [`Maintain`][Maintain] 💪🏻 how to build the full bundled-electron
profile matrix and tightened the safety it provides around in-flight config
files.

### Added

- **Multi-profile build support** for [`Mountain`][Mountain] ⛰️, Electron, and
  compiler variants (`214ce63`, 2026-04-20). One entry point now handles every
  profile we ship the binary against.
- **Comprehensive README expansion** (`f474c38`, 2026-04-05) with a
  benefit-focused rewrite (`3a24011`, `1cebdaa`, 2026-04-04).
- **Crate-level rustdoc** rewritten benefit-first in `Library.rs` (`da7cd07`,
  2026-04-04).
- **CHANGELOG history rebuild** (`b582776`, 2026-04-16; `648a928` 2026-04-17)
  with quarter-based versioning.

### Changed

- **Wildcard re-exports removed**, explicit module paths enforced (`ca7ac56`,
  2026-04-18). Brought [`Maintain`][Maintain] 💪🏻 in line with our "no `pub use`
  flattening" rule - call sites now spell the full reverse-hierarchical path.
- **Consistent Rust formatting** applied to Rhai config tests (`9b19fb5`,
  2026-04-11).
- **Spaces after colons removed** in struct definitions and parameters
  (`3d0702d`, 2026-04-07) to match `rustfmt.toml`'s `space_after_colon = false`.
- **`.gitmodules` formatting fixed**, ignore directive added (`053e6d1`,
  2026-04-06).

## [v2.0] - Editor Launch (Q1 2026)

We hardened the build-system entry point and the configuration guard machinery
during the editor-launch cycle.

### Added

- **Guard disarm mechanism** in `Maintain/Build` to preserve modified configs
  (`a12cf4f`, 2026-03-03). Before this, an interrupted build could leave a
  half-rewritten config on disk; the disarm pass makes the rewrite
  transactional.

### Changed

- **Binary entry point restructured** with a dedicated `main.rs` (`394b1e0`,
  2026-02-27). Cleared the way for the multi-profile support that landed in
  v2.1.
- **Refactor TODOs reclassified as DEPENDENCY** (`eac0bcf`, 2026-03-04) so the
  remaining backlog tracks against external work instead of stalling on internal
  tags.
- **Workbench fix** (`dd14174`, 2026-02-13) - the consumer-side build glue
  learned to drive the new bundled-electron boot path.

## [v1.3] - Dependency Maintenance (Q4 2025)

Continuous Dependabot rolls and submodule pin updates; no substantive source
changes through October-December 2025.

## [v1.2] - Full-Stack Integration (Q3 2025)

### Added

- **Compiled executables** for debug and release configurations refreshed across
  the build-tools surface (`9d3e441`, 2025-07-10; `b2b096d`, 2025-06-26;
  `3eb3bcc`, 2025-06-20).
- **Node.js sidecar version bundling support** (`a1fe1f2`, 2025-06-23) -
  [`Maintain`][Maintain] 💪🏻 now stamps the bundled Node version into the build
  manifest so [`Cocoon`][Cocoon] 🦋 and the workbench agree on which runtime
  they're loading.

## [v1.1] - Architecture Buildout (Build System Rewrite, May 2025)

The pivot cycle. We replaced the early scripted binary module with a real
structured build system - the foundation everything in v1.2 and v2.x sits on.

### Added

- **Structured build system** replacing the binary module (`3d73508`,
  2025-05-29). End of the "ad-hoc shell scripts" era.
- **Build-flag restructure + compile environment support** (`1776397`,
  2025-05-31).
- **Binary build configurability** for [`Mountain`][Mountain] ⛰️ (`15a5576`,
  2025-05-29).
- **Initial `.gitignore`** (`a0b8253`, 2025-05-29). The build now has a clear
  story for what's tracked vs generated.
- **`.gitignore` updated** to exclude build artefacts while preserving the
  executables themselves (`9e19fb4`, 2025-05-29).

### Changed

- **Re-licensed to CC0 1.0 Universal** (`bb8ffc4`, 2025-05-22), then **migrated
  to Land Public License v1.0** (`935706d`, 2025-05-10) - the licence we
  converged on across the fleet.
- **Documentation URL protocols normalised to lowercase** (`18ea720`,
  2025-05-20).
- **Queue submodule** kept current with rolling updates (`32b7c99` 2025-05-09,
  `330f673` 2025-05-10, `6786c3a` 2025-05-11, `62cddee` 2025-05-20, `f5254f4`
  2025-05-22, `8e1f588` 2025-05-01).

## [v1.0] - Integration Phase (Q1-Q2 2025)

Maintenance-heavy cycle. Continuous Dependabot rolls and Queue submodule updates
with one substantive commit (`02fc9db`, 2025-03-21) tracking the latest Queue
commit. The structured build system arrived in v1.1 above.

## [v0.x] - Project Inception (2024)

[`Maintain`][Maintain] 💪🏻 existed as the catch-all build/CI repository through
2024

- nearly all 200+ commits in this window were `squash!` consolidation or
  Dependabot rolls. The first substantive code didn't land until the
  build-system rewrite in **May 2025** (v1.1 above).

### Added (2024-01-30)

- **Initial commit** (`defc832`) - empty repository scaffold with the standard
  CI metadata.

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
