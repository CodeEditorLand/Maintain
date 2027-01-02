/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::Table: every layered `.env.Land*` file in projection order.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/Table
 *
 * ## Contract
 *
 * - `Fn() -> &'static [Layer]`: assembles the per-layer leaf rows in canonical projection order.
 * - Row data is owned by the sibling `Layers::<File>` leaves; no row values live here.
 *
 * ## Limits
 *
 * - Assembly only; validation/rendering stay in `Validate`/`Render`.
 */

pub fn Fn() -> &'static [Layer] {
	static ROWS: &[Layer] = &[
		super::EnvLandBase::Const,
		super::EnvLandBundled::Const,
		super::EnvLandExtensions::Const,
		super::EnvLandNode::Const,
		super::EnvLandProduction::Const,
		super::EnvLandProductionBundled::Const,
		super::EnvLandProductionExtensions::Const,
		super::EnvLandProductionNode::Const,
		super::EnvLandProductionTelemetry::Const,
		super::EnvLandProductionDiagnostics::Const,
		super::EnvLandProductionShim::Const,
		super::EnvLandTelemetry::Const,
		super::EnvLandDiagnostics::Const,
		super::EnvLandShim::Const,
		super::EnvLandRustOnly::Const,
		super::EnvLandReactor::Const,
		super::EnvLandFull::Const,
		super::EnvLandNodeFirst::Const,
	];

	ROWS
}

use super::super::super::Model::Layer;
