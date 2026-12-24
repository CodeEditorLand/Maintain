//! # Viewer::Publish::Assets: the viewer container's projected constants and sources
//!
//! ## Contract
//!
//! - `Directory::Const`: the directory the container's crate lives in, below
//!   the Land root.
//! - `Tag::Const`: the image tag this repository builds and runs.
//! - `Name::Const`: the container name, so a rerun replaces the running one.
//! - `Dockerfile::Const`, `Compose::Const`, `Dockerignore::Const` and
//!   `Collector::Const`: the carried text assets.
//!
//! ## Limits
//!
//! - Does not project or build; `Fn::Fn`, `Run::Fn` and `Port::Fn` read these
//!   constants.
//!
//! Schema index: `Assets` declares its seven constant leaves.

pub mod Collector;

pub mod Compose;

pub mod Directory;

pub mod Dockerfile;

pub mod Dockerignore;

pub mod Name;

pub mod Tag;
