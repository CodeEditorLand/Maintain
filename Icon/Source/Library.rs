//! # Icon: one SVG template per identity, one generated icon set per build variant
//!
//! ## Contract
//!
//! - `Variant`: maps the resolved build flavours onto the icon variant key and
//!   its accent recipe, and resolves feature-gated Reactor builds.
//! - `SVG`: reads the Land-local SVG with `roxmltree` and renders the selected
//!   variant as SVG text, filling accent, mark and accent-stroke roles.
//! - `Raster`: parses the rendered SVG with `usvg` and rasterises it with
//!   `resvg` into the PNG, ICO and ICNS files Tauri consumes.
//! - `Set`: owns the output names, deterministic write-if-changed publication
//!   and the ordered `bundle.icon` / tray paths returned to the build.
//! - `Fn`: the one entry point shared by the build driver and `Maintain Icon`.
//! - `Workbench`: overlays the resolved variant's rendered SVG on the built
//!   workbench product-logo asset (`vs/workbench/browser/media/code-icon.svg`)
//!   so the titlebar `.window-appicon` and every other product-logo consumer
//!   show the same icon Tauri uses, not upstream's VS Code logo.
//!
//! ## Limits
//!
//! - Does not read Asset at build time; the selected Land-local SVG is the only
//!   art input per variant (`app-icon.svg`, or `app-icon-reactor.svg` for
//!   Reactor).
//! - Does not rasterise inside Topcoat; Topcoat may render SVG text, while
//!   `resvg` owns pixels.

#[macro_use]
pub mod Lexeme;

pub mod Fn;

pub mod Raster;

pub mod Set;

pub mod SVG;

pub mod Variant;

pub mod Workbench;
