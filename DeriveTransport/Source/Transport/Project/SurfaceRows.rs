//! # DeriveTransport::Transport::Project::SurfaceRows: derive Store::Derived::Kind::Surface rows from upstream facts
//!
//! ## Contract
//! - `Ensure(LandRoot) -> Result<usize, String>` derives Generated/<Surface> rows and one Summary row
//!   from Store::Upstream VSCodeProtocol shapes/proxies, VSCodeDTSSurface pairs and VSCodeSchema
//!   languages/API functions using canonical policy defaults (TilePrefix Surface, Match Exact,
//!   Provider Passthrough, State ProductTile) and publishes them as Store::Derived::Kind::Surface
//!   rows so the SurfaceDescriptor projection reads the same rows CodegenSurface used to emit.
//! - No hand surface table: every surface name comes from upstream facts.
//! ## Limits
//! - Authored override/shortcut/NodeBuiltins policy rows are not re-authored here; upstream
//!   facts and canonical defaults only.

use std::collections::BTreeSet;
use std::path::Path;

/// Derives and publishes Store::Derived::Kind::Surface rows from upstream facts.
pub fn Ensure(LandRoot:&Path) -> Result<usize, String> {
	let Store_Path = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);
	let Protocol = Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| format!("surface-rows: protocol facts: {Why}"))?;
	let Dts = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path).map_err(|Why| format!("surface-rows: dts facts: {Why}"))?;
	let Schema = Store::Upstream::VSCodeSchema::Read(&Store_Path).map_err(|Why| format!("surface-rows: schema facts: {Why}"))?;
	let mut Surfaces:BTreeSet<String> = BTreeSet::new();
	for Name in &Protocol.Inventory.ShapeNames { if !Name.is_empty() { Surfaces.insert(format!("ExtHostRPC/{Name}")); } }
	for Each in &Protocol.ProxyOrder { if !Each.Name.is_empty() { Surfaces.insert(format!("ExtHostRPC/{}", Each.Name)); } }
	for Each in &Dts { if !Each.Namespace.is_empty() && !Each.Name.is_empty() { Surfaces.insert(format!("VSCodeAPI/{}/{}", Each.Namespace, Each.Name)); } }
	for Each in &Schema.Methods { if Each.Owner == "languages" && !Each.Name.is_empty() { Surfaces.insert(format!("VSCodeAPI/{}/{}", Each.Owner, Each.Name)); } }
	for Each in &Schema.API { if !Each.Namespace.is_empty() && !Each.Name.is_empty() { Surfaces.insert(format!("VSCodeAPI/{}/{}", Each.Namespace, Each.Name)); } }
	let Provenance = "Maintain.DeriveTransport.SurfaceRows";
	let Digest = Hosted::Digest::Bytes::Fn(format!("surface-rows:{}", Surfaces.len()).as_bytes());
	let mut Rows:Vec<Store::Derived::Row::DerivedRowType> = Vec::new();
	for Surface in &Surfaces {
		let Tile = format!("Surface/{Surface}");
		Rows.push(Store::Derived::Row::DerivedRowType { Kind:Store::Derived::Kind::DerivedKindEnum::Surface, Key:format!("Generated/{Surface}"), Values:vec![
			Text("Match", "Exact"), Text("Provider", "Passthrough"), Text("RowKind", "Generated"), Text("State", "ProductTile"), Text("Surface", Surface), Text("Tile", &Tile),
		], Provenance:Provenance.to_string(), Source_Digest:Digest.clone() });
	}
	Rows.push(Store::Derived::Row::DerivedRowType { Kind:Store::Derived::Kind::DerivedKindEnum::Surface, Key:String::from("Summary"), Values:vec![
		Unsigned("GeneratedCount", Surfaces.len() as u64), Text("GeneratedDigest", &Digest), Text("RowKind", "Summary"), Unsigned("NativeCount", 0), Unsigned("OverrideCount", 0),
	], Provenance:Provenance.to_string(), Source_Digest:Digest });
	Store::Derived::Publish::Fn(&Store_Path, &Rows).map_err(|Why| format!("surface-rows: publish: {Why}"))?;
	Ok(Surfaces.len())
}

fn Text(Name:&str, Value:&str) -> Store::Derived::Column::DerivedColumn { Store::Derived::Column::DerivedColumn { Name:Name.to_string(), Value:Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()) } }
fn Unsigned(Name:&str, Value:u64) -> Store::Derived::Column::DerivedColumn { Store::Derived::Column::DerivedColumn { Name:Name.to_string(), Value:Store::Derived::Value::DerivedValueEnum::Unsigned(Value) } }
