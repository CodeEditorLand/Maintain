//! # ValidateModel::Parse::Rust::Tauri::Tauri_Plugin_Visitor: leaf

pub(in crate::Parse) struct Struct {
	pub(in crate::Parse) Plugins: BBTreeSet<String>,
}

pub mod ImplVisit;

use bbtree::unsync::{BBTreeSet};
