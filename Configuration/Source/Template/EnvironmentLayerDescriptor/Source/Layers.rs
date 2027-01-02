/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers: every layered `.env.Land*` file in projection order.
 *
 * @module Template::EnvironmentLayerDescriptor/Source/Layers
 *
 * ## Contract
 *
 * - Thin `pub mod` router over one-export leaves: `Table::Fn()` returns the canonical ordered `[Layer]` rows;
 *   each `EnvLand*` leaf owns one `Const: Layer` row.
 *
 * ## Limits
 *
 * - Declaration/router only; rows live in leaves, projection/validation in sibling modules.
 */

pub mod Table;

pub mod EnvLandBase;
pub mod EnvLandBundled;
pub mod EnvLandExtensions;
pub mod EnvLandNode;
pub mod EnvLandProduction;
pub mod EnvLandProductionBundled;
pub mod EnvLandProductionExtensions;
pub mod EnvLandProductionNode;
pub mod EnvLandProductionTelemetry;
pub mod EnvLandProductionDiagnostics;
pub mod EnvLandProductionShim;
pub mod EnvLandTelemetry;
pub mod EnvLandDiagnostics;
pub mod EnvLandShim;
pub mod EnvLandRustOnly;
pub mod EnvLandReactor;
pub mod EnvLandFull;
pub mod EnvLandNodeFirst;
