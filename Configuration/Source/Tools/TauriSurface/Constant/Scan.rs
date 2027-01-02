//! # Tools::TauriSurface::Constant::Scan: core plugin names, scanned source extensions, skipped directories, CSP directives and loopback hosts
//!
//! ## Contract
//!
//! - Schema index: declares the children `CorePlugins`, `CspDirectives`,
//!   `LoopbackHosts`, `SkipDirectories`, `SourceExtensions`; holds no
//!   definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: core plugin names, scanned source extensions, skipped directories,
//! CSP directives and loopback hosts.

pub mod CorePlugins;

pub mod CspDirectives;

pub mod LoopbackHosts;

pub mod SkipDirectories;

pub mod SourceExtensions;
