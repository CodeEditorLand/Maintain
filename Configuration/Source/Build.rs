//! # Build: one Land build transaction
//!
//! ## What this is
//!
//! Everything a build needs: the argument set, the fallback values, the RAII
//! guard that restores a configuration file, the error enum, the logger, the
//! Tauri target triple, the three configuration editors, the two text
//! helpers, the orchestration itself, and the configuration-driven sub-CLI.
//!
//! ## Why it exists
//!
//! A build is one transaction: it renames the product, edits `Cargo.toml`,
//! `tauri.conf.json` and `Info.plist`, stages a Node.js sidecar, runs the
//! command, and puts every file back. Keeping the pieces under one context
//! means the transaction has one owner and the restore path sits beside the
//! edits it undoes.
//!
//! ## What it refuses
//!
//! - A second editor: each configuration file has exactly one writer.
//! - A renamed contract: the build command, the environment variable names, the
//!   generated product name and the configuration keys keep their spelling.
//! - A leaked temporary file: the guard restores on drop.
//!
//! Schema index: `Build` declares the pieces of one build transaction.

pub mod Argument;

pub mod CLI;

pub mod Edit;

pub mod Environment;

pub mod Error;

pub mod Export;

pub mod Infer;

pub mod Substitute;

pub mod Fallback;

pub mod Guard;

pub mod Manifest;

pub mod Process;

pub mod Run;

pub mod Target;

pub mod Text;
