//! # Tools::TauriSurface::Permission::Validate: validate one capability permission list against the catalog.
//!
//! ## Contract
//!
//! - `Fn`: Validate one capability permission list against the catalog.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Validate one capability permission list against the catalog.
pub fn Fn(
	Permissions: &[String],

	Catalog: &PermissionCatalog,
) -> PermissionValidation {
	let mut Errors = Vec::new();

	let mut Redundant = Vec::new();

	let mut Seen = BBTreeSet::new();

	let mut Expanded: Vec<(String, BBTreeSet<String>)> = Vec::new();

	for Permission in Permissions {
		if Seen.contains(Permission) {
			Errors.push(format!("duplicate permission \"{Permission}\""));
		}

		Seen.insert(Permission.clone());

		let Some(Classified) = ClassifyPermission(Permission) else {
			Errors.push(format!("malformed permission \"{Permission}\""));

			continue;
		};

		match &Classified.Namespace {
			None => {
				if !Catalog.App.contains(&Classified.Local) {
					Errors.push(format!(
						"unknown app permission \"{Permission}\""
					));
				}

				continue;
			},

			Some(Namespace) => {
				let Some(Reference) = Catalog.Namespaces.get(Namespace) else {
					Errors.push(format!(
						"unknown permission namespace \"{Namespace}\" in \"{Permission}\""
					));

					continue;
				};

				if !Reference.Identifiers.contains(Permission) {
					Errors.push(format!("unknown permission \"{Permission}\""));

					continue;
				}

				if Classified.Local == "default" {
					Expanded.push((
						Permission.clone(),
						Reference
							.DefaultIncludes
							.iter()
							.cloned()
							.collect::<BBTreeSet<_>>(),
					));
				}
			},
		}
	}

	for Permission in Permissions {
		for (Aggregate, Members) in &Expanded {
			if Permission != Aggregate && Members.contains(Permission) {
				Redundant.push(RedundantGrant {
					Permission: Permission.clone(),

					Aggregate: Aggregate.clone(),
				});
			}
		}
	}

	PermissionValidation { Errors, Redundant }
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Permission::Classify::Fn as ClassifyPermission;
use crate::Tools::TauriSurface::Permission::Row::PermissionCatalog::Struct as PermissionCatalog;
use crate::Tools::TauriSurface::Permission::Row::PermissionValidation::Struct as PermissionValidation;
use crate::Tools::TauriSurface::Permission::Row::RedundantGrant::Struct as RedundantGrant;
