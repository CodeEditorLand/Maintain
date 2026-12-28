//! # WorkspaceTopology::Contract: schema tags, projection paths and finding vocabulary
//!
//! ## Contract
//!
//! - Holds the workspace topology schema, derivation identity, projection
//!   paths, the alias-block markers and the closed finding vocabulary shared by
//!   the collector, renderer, emitter and gate.
//! - `Alias_Begin` / `Alias_End`: the line markers that delimit a generated
//!   source-alias block inside a TypeScript configuration file. JSON manifests
//!   (`package.json`, `tsconfig*.json`, `Cargo.toml`) are owned by member key,
//!   never by comments.
//!
//! ## Limits
//!
//! - Constants and pure naming helpers only; no file reads or writes.

/// Workspace topology schema tag.
pub const Schema:&str = "Land.WorkspaceTopology/1";

/// Shared derivation domain id.
pub const Domain_ID:&str = "Maintain.WorkspaceTopology";

/// Shared derivation domain version.
pub const Domain_Version:&str = "workspace-topology/1";

/// Producer named in banners, certificates and the map header.
pub const Generator:&str = "Maintain WorkspaceTopology";

/// Exact command that regenerates the topology projections and manifests.
pub const Regen_Command:&str = "cargo run -q -p Maintain -- WorkspaceTopology";

/// Typed Rust projection of the workspace topology.
pub const Rust_Projection_Relative:&str = "Element/Maintain/Configuration/Generated/WorkspaceTopology/WorkspaceTopology.rs";

/// Typed TypeScript projection of the workspace topology.
pub const TypeScript_Projection_Relative:&str = "Element/Common/TypeScript/Generated/WorkspaceTopology/WorkspaceTopology.ts";

/// Line marker opening a generated source-alias block.
pub const Alias_Begin:&str = "// <workspace-topology:alias:begin>";

/// Line marker closing a generated source-alias block.
pub const Alias_End:&str = "// <workspace-topology:alias:end>";

/// Root Cargo workspace manifest, relative to the Land root.
pub const Cargo_Manifest_Relative:&str = "Cargo.toml";

/// Finding: a `package.json` `exports` map differs from the projection.
pub const Finding_Export_Drift:&str = "ExportDrift";

/// Finding: a `package.json` internal dependency entry differs from the
/// projected workspace edge.
pub const Finding_Dependency_Drift:&str = "DependencyDrift";

/// Finding: an undeclared `@codeeditorland/*` dependency entry is present.
pub const Finding_Unexpected_Internal_Dependency:&str =
	"UnexpectedInternalDependency";

/// Finding: a declared external pin (published internal package or platform
/// binary) changed or is missing.
pub const Finding_External_Pin_Drift:&str = "ExternalPinDrift";

/// Finding: a `tsconfig*.json` `compilerOptions.paths` map differs from the
/// projection.
pub const Finding_Tsconfig_Paths_Drift:&str = "TsconfigPathsDrift";

/// Finding: a source-alias marker line is missing from a TypeScript
/// configuration file.
pub const Finding_Source_Alias_Marker_Missing:&str = "SourceAliasMarkerMissing";

/// Finding: the generated source-alias block interior differs from the
/// projection.
pub const Finding_Source_Alias_Drift:&str = "SourceAliasDrift";

/// Finding: root `[workspace] members` differs from the discovered crates.
pub const Finding_Cargo_Members_Drift:&str = "CargoMembersDrift";

/// Finding: an internal `[workspace.dependencies]` path entry differs from the
/// projection.
pub const Finding_Cargo_Workspace_Dependency_Drift:&str =
	"CargoWorkspaceDependencyDrift";

/// Finding: a member crate's internal dependency edge does not resolve to a
/// projected workspace dependency or member crate.
pub const Finding_Cargo_Internal_Edge_Invalid:&str = "CargoInternalEdgeInvalid";

/// Finding: an ownership input location is absent on disk.
pub const Finding_Ownership_Input_Missing:&str = "OwnershipInputMissing";

/// Finding: an ownership input export/alias does not match the export map or
/// source-alias projection.
pub const Finding_Ownership_Input_Drift:&str = "OwnershipInputDrift";

/// Finding: a manifest is absent or cannot be parsed.
pub const Finding_Manifest_Unreadable:&str = "ManifestUnreadable";

/// Finding: the authored topology definition itself is inconsistent
/// (duplicate package key, export subpath or internal package edge).
pub const Finding_Definition_Invalid:&str = "DefinitionInvalid";

/// The Element owner of a workspace-relative path.
pub fn Host(Path:&str) -> String {

	if let Some(Rest) = Path.strip_prefix("Element/") {
		return Rest
			.split('/')
			.next()
			.filter(|Each| !Each.is_empty())
			.unwrap_or("Maintain")
			.to_string();
	}

	if Path.starts_with("Target/") {
		return String::from("Runtime");
	}

	String::from("Maintain")
}

/// Whether a path is an internal workspace crate path (`Element/` or
/// `Substrate/`).
pub fn Is_Internal_Crate_Path(Path:&str) -> bool {

	Path.starts_with("Element/") || Path.starts_with("Substrate/")
}
