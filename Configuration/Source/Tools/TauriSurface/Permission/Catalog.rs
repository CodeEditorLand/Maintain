//! # Tools::TauriSurface::Permission::Catalog: loading the vendored core and plugin permission catalog
//!
//! ## Contract
//!
//! - Schema index: declares the children `Load`; holds no definition of its
//!   own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: loading the vendored core and plugin permission catalog.

pub mod Load;
