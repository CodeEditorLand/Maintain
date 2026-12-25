//! # Icon: one SVG source, one generated icon set per build variant
//!
//! ## Contract
//!
//! - `Variant`: maps the resolved build flavours onto the icon variant key and
//!   its accent recipe.
//! - `SVG`: reads the Land-local SVG with `roxmltree` and renders the selected
//!   variant as SVG text.
//! - `Raster`: parses the rendered SVG with `usvg` and rasterises it with
//!   `resvg` into the PNG, ICO and ICNS files Tauri consumes.
//! - `Set`: owns the output names, deterministic write-if-changed publication
//!   and the ordered `bundle.icon` / tray paths returned to the build.
//! - `Fn`: the one entry point shared by the build driver and `Maintain Icon`.
//!
//! ## Limits
//!
//! - Does not read Asset at build time; the one Land-local SVG is the only art
//!   input.
//! - Does not rasterise inside Topcoat; Topcoat may render SVG text, while
//!   `resvg` owns pixels.

pub mod Fn;

pub mod Raster;

pub mod Set;

pub mod SVG;

pub mod Variant;
