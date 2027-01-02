//! # Tools::TauriSurface::Constant::Source: authored source roots and tracked Tauri config/MIME inputs
//!
//! ## Contract
//!
//! - Schema index: declares the children `CorePermissions`, `DefaultMimeTable`,
//!   `Descriptor`, `MountainSource`, `PluginPermissions`, `ProfileInputRoots`,
//!   `TauriConfigBase`, `TauriConfigProd`, `TauriConfigStore`; holds no
//!   definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: authored source roots and tracked Tauri config/MIME inputs.

pub mod CorePermissions;

pub mod DefaultMimeTable;

pub mod Descriptor;

pub mod MountainSource;

pub mod PluginPermissions;

pub mod ProfileInputRoots;

pub mod TauriConfigBase;

pub mod TauriConfigProd;

pub mod TauriConfigStore;
