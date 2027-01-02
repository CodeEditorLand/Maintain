//! # Tools::TauriSurface::Permission::Row: parsed permission, reference, catalog and grant rows
//!
//! ## Contract
//!
//! - Schema index: declares the children `ClassifiedPermission`,
//!   `ParsedPermissions`, `PermissionCatalog`, `PermissionReference`,
//!   `PermissionValidation`, `RedundantGrant`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: parsed permission, reference, catalog and grant rows.

pub mod ClassifiedPermission;

pub mod ParsedPermissions;

pub mod PermissionCatalog;

pub mod PermissionReference;

pub mod PermissionValidation;

pub mod RedundantGrant;
