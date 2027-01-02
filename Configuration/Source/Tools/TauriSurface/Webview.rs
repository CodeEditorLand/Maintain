//! # Tools::TauriSurface::Webview: authored webview source scanning for required plugin permissions
//!
//! ## Contract
//!
//! - Schema index: declares the children `Derive`, `Permission`, `Scan`,
//!   `WalkFiles`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: authored webview source scanning for required plugin permissions.

pub mod Derive;

pub mod Permission;

pub mod Scan;

pub mod WalkFiles;
