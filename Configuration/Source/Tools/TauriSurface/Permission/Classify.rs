//! # Tools::TauriSurface::Permission::Classify: split a permission identifier into its namespace and local name.
//!
//! ## Contract
//!
//! - `Fn`: Split a permission identifier into its namespace and local name.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Split a permission identifier into its namespace and local name.
pub fn Fn(Permission: &str) -> Option<ClassifiedPermission> {
	if Permission.starts_with("core:") {
		let Parts = Permission.split(':').collect::<Vec<_>>();

		if Parts.len() < 3 {
			return None;
		}

		return Some(ClassifiedPermission {
			Namespace: Some(format!("{}:{}", Parts[0], Parts[1])),

			Local: Parts[2..].join(":"),

			Core: true,
		});
	}

	if let Some((Namespace, Local)) = Permission.split_once(':') {
		return Some(ClassifiedPermission {
			Namespace: Some(Namespace.to_string()),

			Local: Local.to_string(),

			Core: false,
		});
	}

	Some(ClassifiedPermission {
		Namespace: None,

		Local: Permission.to_string(),

		Core: false,
	})
}

use crate::Tools::TauriSurface::Permission::Row::ClassifiedPermission::Struct as ClassifiedPermission;
