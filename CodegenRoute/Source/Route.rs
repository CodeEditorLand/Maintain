//! # CodegenRoute::Route: project the canonical route table to TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::Domain::Route::Routes::Validate`,
//!   `Common::Domain::Route::Overlays::Validate` and
//!   `Common::Domain::RouteShell::Table::Validate`, render the twelve route
//!   projections through the Common renderers (Cocoon `RoutePolicies.ts`; Sky
//!   `ShellTable.ts`; Wind `RouteCatalog.ts`, `RoutePresets.ts`, `Profiles.ts`,
//!   `ProfileRoutes.ts`, `Overlays.ts`, `ShellVariants.ts` and the four
//!   `Route/Dimension/*Value.ts` unions), write each only when its bytes differ
//!   and `DryRun` is false, and return whether any file changed. The eight
//!   route/shell projections are canonical `Container<RouteRowKind>` rows; the
//!   four dimension projections are the closed route-dimension unions.
//! - `MUST` derive every byte from the Common renderers (mechanism: the Common
//!   renderers are the only text source; no route, policy, shape, axis, status
//!   or note is repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in projections are
//!   byte-identical to the Common drift tests (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   each renderer owns the canonical provenance line).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical route-owner source digest (the
//!   `Route` and `RouteShell` renderer trees plus the shared
//!   `Common::Generated::TS_Container_Import` header owner), renderer identity
//!   and producer before rendering; a hit whose existing output still has its
//!   recorded SHA-256 skips rendering and writing, and a miss renders, writes
//!   verbatim (or compares on a dry run) and records the pre-render marker on
//!   a real run.
//! - Refuses an invalid route table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate rows; `Common::Domain::Route::Routes` owns the
//!   table, validator and accessors and `Common::Domain::Route::Project` owns
//!   the renderers.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.

/// Emit the generated route TypeScript projections.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	Common::Domain::Route::Routes::Validate().map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("route table: {Cause}"))
	})?;

	Common::Domain::RouteShell::Table::Validate().map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("shell table: {Cause}"))
	})?;

	Common::Domain::Route::Overlays::Validate().map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("overlay table: {Cause}"))
	})?;

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			&::Generator::Provenance::Digest::Tree::Directory::Fn(
				&LandRoot
					.join("Element/Common/Configuration/Source/Domain/Route"),
			)
			.map(|(SHA, _)| SHA)
			.unwrap_or_default(),
			&::Generator::Provenance::Digest::Tree::Directory::Fn(
				&LandRoot.join(
					"Element/Common/Configuration/Source/Domain/RouteShell",
				),
			)
			.map(|(SHA, _)| SHA)
			.unwrap_or_default(),
			&::Generator::Codegen::Engine::Emit::Skip::Digest_File(
				&LandRoot.join(
					"Element/Common/Configuration/Source/Generated.rs",
				),
			),
		]);

	let Projections: [(&str, &str, &str, fn() -> String); 12] = [
		(
			"Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
			"Codegen::Generator::Route::RoutePolicies/1",
			"route-policies projection",
			Common::Domain::Route::Project::RoutePolicies,
		),
		(
			"Element/Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts",
			"Codegen::Generator::Route::RouteCatalog/1",
			"route-catalog projection",
			Common::Domain::Route::Project::RouteCatalog,
		),
		(
			"Element/Wind/Source/Configuration/Route/Value/RoutePresets.ts",
			"Codegen::Generator::Route::RoutePresets/1",
			"route-presets projection",
			Common::Domain::Route::Project::RoutePresets,
		),
		(
			"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",
			"Codegen::Generator::Route::ShellTable/1",
			"shell-table projection",
			Common::Domain::RouteShell::Project::ShellTable,
		),
		(
			"Element/Wind/Source/Configuration/Route/Value/Profiles.ts",
			"Codegen::Generator::Route::Profiles/1",
			"route-profiles projection",
			Common::Domain::Route::Project::Profiles,
		),
		(
			"Element/Wind/Source/Configuration/Route/Value/ProfileRoutes.ts",
			"Codegen::Generator::Route::ProfileRoutes/1",
			"profile-routes projection",
			Common::Domain::Route::Project::ProfileRoutes,
		),
		(
			"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",
			"Codegen::Generator::Route::Overlays/1",
			"route-overlays projection",
			Common::Domain::Route::Project::Overlays,
		),
		(
			"Element/Wind/Source/Configuration/Route/Value/ShellVariants.ts",
			"Codegen::Generator::Route::ShellVariants/1",
			"shell-variants projection",
			Common::Domain::RouteShell::Project::ShellVariants,
		),
		(
			"Element/Wind/Source/Configuration/Route/Dimension/ShellValue.ts",
			"Codegen::Generator::Route::DimensionShell/1",
			"shell-dimension projection",
			Render_Dimension_Shell,
		),
		(
			"Element/Wind/Source/Configuration/Route/Dimension/WorkbenchValue.ts",
			"Codegen::Generator::Route::DimensionWorkbench/1",
			"workbench-dimension projection",
			Render_Dimension_Workbench,
		),
		(
			"Element/Wind/Source/Configuration/Route/Dimension/ExtensionHostValue.ts",
			"Codegen::Generator::Route::DimensionExtensionHost/1",
			"extension-host-dimension projection",
			Render_Dimension_ExtensionHost,
		),
		(
			"Element/Wind/Source/Configuration/Route/Dimension/TransportValue.ts",
			"Codegen::Generator::Route::DimensionTransport/1",
			"transport-dimension projection",
			Render_Dimension_Transport,
		),
	];

	let mut Changed = false;

	for (Relative, Renderer, Label, Render) in Projections {
		Changed |= ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
			LandRoot,
			&LandRoot.join(Relative),
			"Maintain Codegen Route",
			Renderer,
			&Material,
			DryRun,
			Label,
			Render,
		)?;
	}

	Ok(Changed)
}

fn Render_Dimension_Shell() -> String {
	Common::Domain::Route::Project::Dimension_TypeScript("Shell")
		.unwrap_or_default()
}

fn Render_Dimension_Workbench() -> String {
	Common::Domain::Route::Project::Dimension_TypeScript("Workbench")
		.unwrap_or_default()
}

fn Render_Dimension_ExtensionHost() -> String {
	Common::Domain::Route::Project::Dimension_TypeScript("ExtensionHost")
		.unwrap_or_default()
}

fn Render_Dimension_Transport() -> String {
	Common::Domain::Route::Project::Dimension_TypeScript("Transport")
		.unwrap_or_default()
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
