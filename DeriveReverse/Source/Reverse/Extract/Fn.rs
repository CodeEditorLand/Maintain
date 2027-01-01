//! # DeriveReverse::Reverse::Extract::Fn: Read the authored policy table.
//!
//! ## Contract
//!
//! - `Fn`: Read the authored policy table.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract`; the parent module owns the
//!   shared contract.

/// Read the authored policy table.
///
/// # Errors
///
/// Returns `Err` when a named value is missing, is not valid JSON for its
/// expected type, or contains an empty or duplicate entry.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Policy::Struct::ProjectPolicy, Vec<String>> {
	let mut RouteKeys: BBTreeMap<String, String> = BBTreeMap::new();

	let KeyGroups: Vec<KeyGroup> = Parse(Text, "RouteKeyGroups")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in KeyGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: RouteKeyGroups has an empty reason"
			)]);
		}

		for Key in Group.Keys {
			if Key.is_empty() {
				return Err(vec![format!(
					"{Path}: RouteKeyGroups has an empty key"
				)]);
			}

			if RouteKeys.insert(Key.clone(), Group.Reason.clone()).is_some() {
				return Err(vec![format!(
					"{Path}: duplicate RouteKeyGroups key `{Key}`"
				)]);
			}
		}
	}

	let mut RouteBindings: BBTreeMap<String, Policy::Binding::PolicyBinding> =
		BBTreeMap::new();

	let BindingGroups: Vec<BindingGroup> = Parse(Text, "RouteBindings")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in BindingGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: RouteBindings has an empty reason"
			)]);
		}

		for Row in Group.Routes {
			if Row.Key.is_empty()
				|| Row.Shape.is_empty()
				|| Row.Proxy.is_empty()
			{
				return Err(vec![format!(
					"{Path}: RouteBindings has an empty key, shape or proxy"
				)]);
			}

			let Entry = Policy::Binding::PolicyBinding {
				Shape: Row.Shape,

				Proxy: Row.Proxy,

				Reason: Group.Reason.clone(),
			};

			if RouteBindings.insert(Row.Key.clone(), Entry).is_some() {
				return Err(vec![format!(
					"{Path}: duplicate RouteBindings key `{}`",
					Row.Key
				)]);
			}
		}
	}

	let mut RouteKinds: BBTreeMap<String, Policy::Kind::PolicyKindRow> =
		BBTreeMap::new();

	let KindGroups: Vec<KindGroup> = Parse(Text, "RouteKindOverrides")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in KindGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: RouteKindOverrides has an empty reason"
			)]);
		}

		for Row in Group.Routes {
			if Row.Key.is_empty() || Row.Kinds.is_empty() {
				return Err(vec![format!(
					"{Path}: RouteKindOverrides has an empty key or kind list"
				)]);
			}

			for Kind in &Row.Kinds {
				if Kind != "Notification" && Kind != "Request" {
					return Err(vec![format!(
						"{Path}: RouteKindOverrides `{}` has unknown kind `{Kind}`",
						Row.Key
					)]);
				}
			}

			let Entry = Policy::Kind::PolicyKindRow {
				Kinds: Row.Kinds,

				Reason: Group.Reason.clone(),
			};

			if RouteKinds.insert(Row.Key.clone(), Entry).is_some() {
				return Err(vec![format!(
					"{Path}: duplicate RouteKindOverrides key `{}`",
					Row.Key
				)]);
			}
		}
	}

	let mut LegacyAlias: Vec<String> = Vec::new();

	let LegacyGroups: Vec<LegacyGroup> = Parse(Text, "LegacyAliasGroups")
		.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for Group in LegacyGroups {
		if Group.Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: LegacyAliasGroups has an empty reason"
			)]);
		}

		for Method in Group.Methods {
			LegacyAlias.push(Method);
		}
	}

	let DynamicShape: BBTreeMap<String, Vec<String>> =
		Parse(Text, "DynamicShapeTargets")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let DynamicProxy: BBTreeMap<String, Vec<String>> =
		Parse(Text, "DynamicProxyTargets")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let DynamicSenderReasons: BBTreeMap<String, String> =
		Parse(Text, "DynamicSenderReasons")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	let IntentionalUnmapped: BBTreeMap<String, String> =
		Parse(Text, "IntentionalUnmappedSenders")
			.map_err(|Each| vec![format!("{Path}: {Each}")])?;

	for (Key, Reason) in &IntentionalUnmapped {
		if Key.is_empty() || Reason.trim().is_empty() {
			return Err(vec![format!(
				"{Path}: IntentionalUnmappedSenders has an empty key or reason"
			)]);
		}
	}

	Ok(Policy::Struct::ProjectPolicy {
		RouteKeys,

		RouteBindings,

		RouteKinds,

		LegacyAlias,

		DynamicShape,

		DynamicProxy,

		IntentionalUnmapped,

		DynamicSenders: {
			let Eliminated: Vec<String> =
				DynamicSenderReasons.keys().cloned().collect();

			Eliminated
		},
	})
}

use bbtree::unsync::BBTreeMap;

use crate::Reverse::{
	Extract::{
		Parse::Fn as Parse,
		Row::{
			BindingGroup::RowBindingGroup as BindingGroup,
			KeyGroup::RowKeyGroup as KeyGroup,
			KindGroup::RowKindGroup as KindGroup,
			LegacyGroup::RowLegacyGroup as LegacyGroup,
		},
	},
	Project::Policy,
};
