//! # DeriveTransport::Transport::Project::SurfaceRows: derive Store::Derived::Kind::Surface rows from upstream facts and typed policy
//!
//! ## Contract
//!
//! - `Ensure(LandRoot) -> Result<usize, String>` derives and publishes every
//!   `Store::Derived::Kind::Surface` row:
//!   - one `Generated/<Surface>` row per typed surface from
//!     `Store::Upstream::VSCodeProtocol` shapes/proxies (`ExtHostRPC/*`),
//!     `Store::Upstream::VSCodeDTSSurface` pairs and
//!     `Store::Upstream::VSCodeSchema` methods/API (`VSCodeAPI/*`) and
//!     `Common::Surface::Policy::NodeBuiltins` (`Node/*`), with tile
//!     `Mountain/<Surface>`, match `exact`, provider `Passthrough` and state
//!     `ProductTile`;
//!   - one `Override/<Surface>` row per `ExtensionAPI::Rows(LandRoot,
//!     &VscodeAPI_Surfaces)` classification, with columns `Evidence`, `Match` =
//!     `exact`, `Provider`, `Reason`, `RowKind` = `Override`, `State` =
//!     `ProductTile`, `Surface` and `Tile`; the classification policy and
//!     manual-tile bindings are owned by
//!     `DeriveTransport::Transport::Project::ExtensionAPI`;
//!   - one `Summary` row carrying the generated count, generated digest,
//!     override count and native replay count.
//! - `MUST` derive only from upstream facts and typed policy (`ExtensionAPI`
//!   and `Common::Surface::Policy`); no surface name, effective provider,
//!   reason or tile id is authored here.
//! - `MUST NOT` fabricate Native replay rows: the manual tile handlers are the
//!   hand-authored host-boundary semantics and no recorded `(Args, Result)`
//!   replay exists; `SurfaceDescriptor` still projects `Native` rows when a
//!   typed producer supplies them.
//! - Refuses an ExtensionAPI classification failure (unknown VSCodeAPI member,
//!   stale policy row, tile-contract mismatch) as `Err(String)`.
//!
//! ## Limits
//!
//! - Declaration tables only; dispatch and host actions stay with the owning
//!   Elements (Mountain tiles and relay).

/// Derives and publishes Store::Derived::Kind::Surface rows from upstream facts
/// and typed policy.
pub fn Ensure(LandRoot: &Path) -> Result<usize, String> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Protocol = Store::Upstream::VSCodeProtocol::Read(&Store_Path)
		.map_err(|Why| format!("surface-rows: protocol facts: {Why}"))?;

	let Dts = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path)
		.map_err(|Why| format!("surface-rows: dts facts: {Why}"))?;

	let Schema = Store::Upstream::VSCodeSchema::Read(&Store_Path)
		.map_err(|Why| format!("surface-rows: schema facts: {Why}"))?;

	let mut Surfaces: BTreeSet<String> = BTreeSet::new();

	for Name in &Protocol.Inventory.ShapeNames {
		if !Name.is_empty() {
			Surfaces.insert(format!("ExtHostRPC/{Name}"));
		}
	}

	for Each in &Protocol.ProxyOrder {
		if !Each.Name.is_empty() {
			Surfaces.insert(format!("ExtHostRPC/{}", Each.Name));
		}
	}

	for Each in &Dts {
		if !Each.Namespace.is_empty() && !Each.Name.is_empty() {
			Surfaces
				.insert(format!("VSCodeAPI/{}/{}", Each.Namespace, Each.Name));
		}
	}

	for Each in &Schema.Methods {
		if Each.Owner == "languages" && !Each.Name.is_empty() {
			Surfaces.insert(format!("VSCodeAPI/{}/{}", Each.Owner, Each.Name));
		}
	}

	for Each in &Schema.API {
		if !Each.Namespace.is_empty() && !Each.Name.is_empty() {
			Surfaces
				.insert(format!("VSCodeAPI/{}/{}", Each.Namespace, Each.Name));
		}
	}

	for Row in Common::Surface::Policy::NodeBuiltins {
		Surfaces.insert(format!("Node/{}", Row.Module));
	}

	let VscodeAPI_Surfaces: Vec<String> = Surfaces
		.iter()
		.filter(|Each| Each.starts_with("VSCodeAPI/"))
		.cloned()
		.collect();

	let Classifications =
		super::ExtensionAPI::Rows(LandRoot, &VscodeAPI_Surfaces)?;

	let Provenance = "Maintain.DeriveTransport.SurfaceRows";

	let Digest = Hosted::Digest::Bytes::Fn(
		format!("surface-rows:{}:{}", Surfaces.len(), Classifications.len())
			.as_bytes(),
	);

	let mut Rows: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Surface in &Surfaces {
		let Tile = format!("Mountain/{Surface}");

		Rows.push(Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::Surface,

			Key: format!("Generated/{Surface}"),

			Values: vec![
				Text("Match", "exact"),
				Text("Provider", "Passthrough"),
				Text("RowKind", "Generated"),
				Text("State", "ProductTile"),
				Text("Surface", Surface),
				Text("Tile", &Tile),
			],

			Provenance: Provenance.to_string(),

			Source_Digest: Digest.clone(),
		});
	}

	for Each in &Classifications {
		Rows.push(Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::Surface,

			Key: format!("Override/{}", Each.Surface),

			Values: vec![
				Text("Evidence", &Each.Evidence),
				Text("Match", "exact"),
				Text("Provider", &Each.Provider),
				Text("Reason", &Each.Reason),
				Text("RowKind", "Override"),
				Text("State", "ProductTile"),
				Text("Surface", &Each.Surface),
				Text("Tile", &Each.Tile),
			],

			Provenance: Provenance.to_string(),

			Source_Digest: Digest.clone(),
		});
	}

	Rows.push(Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::Surface,

		Key: String::from("Summary"),

		Values: vec![
			Unsigned("GeneratedCount", Surfaces.len() as u64),
			Text("GeneratedDigest", &Digest),
			Text("RowKind", "Summary"),
			Unsigned("NativeCount", 0),
			Unsigned("OverrideCount", Classifications.len() as u64),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Digest,
	});

	Store::Derived::Publish::Fn(&Store_Path, &Rows)
		.map_err(|Why| format!("surface-rows: publish: {Why}"))?;

	Ok(Surfaces.len())
}

fn Text(Name: &str, Value: &str) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Unsigned(Name: &str, Value: u64) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value),
	}
}

use std::{collections::BTreeSet, path::Path};
