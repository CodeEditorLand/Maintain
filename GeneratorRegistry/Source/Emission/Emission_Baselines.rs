//! # GeneratorRegistry::Emission::Emission_Baselines: committed emission baseline rows
//!
//! ## Contract
//!
//! - `Fn`: committed emission baseline rows.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission`; the parent owns the shared contract.

/// Committed per-source/per-pattern manual-emission baseline counts. The
/// emission gate fails on a new source, a new pattern, an increased count or
/// a stale count; burn the rows down to empty as emitters convert.
pub fn Fn() -> &'static [Emission_Baseline] {
	static ROWS: &[Emission_Baseline] = &[
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 32,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

			Pattern: Emission_Pattern::Write,

			Count: 13,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 97,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::Write,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 22,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

			Pattern: Emission_Pattern::Write,

			Count: 7,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/CocoonOverlays.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/Dimension_TypeScript.rs",

			Pattern: Emission_Pattern::Write,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/MountainPresets.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/Overlays.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/ProfilePresets.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/ProfileRoutes.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/Profiles.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/RouteCatalog.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/RoutePolicies.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/RoutePolicies.rs",

			Pattern: Emission_Pattern::Write,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/RoutePresets.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Origin_Line.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/RouteShell/Project.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/RouteShell/Project.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 17,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Provider/Registration.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 25,
		},
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Provider/Registration.rs",

			Pattern: Emission_Pattern::Write,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenContract/Source/Contract/Render.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 10,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenContract/Source/Contract/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenContract/Source/Contract/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Write,

			Count: 7,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 13,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Render/TypeScript.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 9,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership/Families.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenProtocol/Source/Protocol/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/RenderAdapters.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/RenderProtocol.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenServices/Source/Services/Registry/RenderTypeScript.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 14,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Write,

			Count: 13,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenSync/Source/Sync/Registry/Channel/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 9,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Write,

			Count: 13,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 11,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Write,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 12,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Write,

			Count: 10,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/CommandWire/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

			Pattern: Emission_Pattern::Write,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 49,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 9,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::Write,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/Derive.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::Find,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DecisionPolicy/Source/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DecisionPolicy/Source/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 17,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DecisionPolicy/Source/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveFactKeys/Source/FactKeys/Render.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 9,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

			Pattern: Emission_Pattern::Find,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 20,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 22,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},
		Emission_Baseline {
			Source: "Element/Maintain/StateAuthority/Source/Library.rs",

			Pattern: Emission_Pattern::Find,

			Count: 16,
		},
		Emission_Baseline {
			Source: "Element/Maintain/StateAuthority/Source/Library.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Maintain/StateAuthority/Source/Library.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

			Pattern: Emission_Pattern::Find,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 40,
		},
		Emission_Baseline {
			Source: "Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

			Pattern: Emission_Pattern::Write,

			Count: 28,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",

			Pattern: Emission_Pattern::Find,

			Count: 7,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",

			Pattern: Emission_Pattern::Write,

			Count: 22,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

			Pattern: Emission_Pattern::Find,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

			Pattern: Emission_Pattern::Write,

			Count: 26,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 19,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Environment/Render.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 11,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Environment/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Environment/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 17,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/ErrorTaxonomy.rs",

			Pattern: Emission_Pattern::Find,

			Count: 11,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/ErrorTaxonomy.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 29,
		},
		Emission_Baseline {
			Source: "Substrate/Hosted/Source/ErrorTaxonomy.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Substrate/Identity/Source/BuildInfo/Render/Rust.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},
		Emission_Baseline {
			Source: "Substrate/Identity/Source/BuildInfo/Render/Rust.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},
		Emission_Baseline {
			Source: "Substrate/Identity/Source/BuildInfo/Render/TypeScript.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},
		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},
	];

	ROWS
}

use crate::Emission::Emission_Baseline::Struct as Emission_Baseline;
use crate::Emission::Emission_Pattern::Enum as Emission_Pattern;
