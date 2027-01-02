//! # FeatureCore::RoutePolicy: route-conditioned capability values and typed variant cells
//!
//! ## Contract
//!
//! - `Apply_Capabilities(Out, ExtensionHost, Transport)` / `Environment_Pairs`:
//!   the one pure route-conditioned capability policy. Stock `ServerNode`
//!   extension-host and `ServerWS` server-transport capabilities resolve to
//!   their stock upstream value only on routes that select them, and the Vine
//!   gRPC `RemoteProcedureCall` capability resolves to `gRPC` only on the
//!   `VinegRPC`/`VinegRPCWeb` transport routes; every other route resolves the
//!   typed `Disabled` value with its route reason. The same policy is written
//!   into the profile environment (`Tier<Capability>`) and applied as the
//!   `FeatureCore::Resolve` fallback, so generated snapshots and the baked
//!   environment agree.
//! - `Cells(Profiles) -> Result<Cells, String>`: one typed cell per `(profile,
//!   registry capability)`, one per `(profile, registry feature)` and one per
//!   `(profile, command path)` derived from the resolved route dimensions
//!   (`Shell`, `Workbench`, `ExtensionHost`, `Transport`), the capability row
//!   and the profile snapshot. Every cell is exactly one of `Stock`
//!   (stock/automatic 1:1), `NativeGlue` (a shared Land host owner) or
//!   `Disabled` with a non-empty reason; an unknown capability, feature, route
//!   dimension, owner or value is an error, never a silent fallback.
//! - Restored registry capabilities classify on Land routes by their declared
//!   domain and strategy: Mountain-default `RustNativeHostBoundary`
//!   capabilities (`Clipboard`, `OpenExternal`, `IPC`, `Terminal`, `SCM`,
//!   `Debug`, `LanguageFeatures`, `Search`, `OutputChannel`, `NativeHost`,
//!   `TreeView`, `Storage`, `Model`, `Auth`, `Encryption`) are
//!   `NativeGlue`/`Mountain`; stock workbench capabilities (`Configuration`,
//!   `Diagnostics`, `DocumentMirror`) are `Stock`/`Sky`; stock extension-host
//!   capabilities (`ExtensionActivation`, `ExtensionScan`, `ModuleCache`) are
//!   `Stock`/`Cocoon`; `Telemetry` is `Stock`/`Mist`; `Tasks` is value-aware
//!   (`Node` is the stock external service, `Mountain` the Land host boundary
//!   and `WebSocket` the stock host tier with the Mountain owner). These match
//!   `FeatureCore::Service::Host_Of`/`Owner_For_Value` and leave Rest-kind
//!   routes on the `Stock`/`Upstream` fallback.
//! - `Host_Owner`: the route-conditioned host/owner pair consumed by
//!   `FeatureCore::ProfileSurfaces` so a Rest-kind profile (Shell `Browser`/
//!   `Node`) never claims a Land Rust host and a Tauri/Electron profile names
//!   the shared host owner it compiles; a stock external cell (`Tasks=Node`)
//!   reports `Host_External`/`External`.
//! - `Problems(Profiles)` / `Matrix_Problems(Matrix)` / `Claim_Problems`: the
//!   gate findings: full capability/feature/command cell coverage, closed cell
//!   classes, disabled reasons, known owners, route-dimension validity and
//!   capability claims compared against the route dimensions (an unknown or
//!   missing cell fails the gate).
//!
//! ## Limits
//!
//! - Pure classification over existing canonical rows; it carries no profile,
//!   capability or feature list of its own, reads no files and writes nothing.
//! - Static classification only: packaged variant probes stay deferred evidence
//!   recorded on the owning tasks; a cell class is never a runtime proof.

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::{
	Model::{CapabilityRow, FeatureRow, FeatureSnapshot, Strategy},
	Registry,
};

/// Cell class: the stock upstream workbench/server/extension-host owns the
/// behavior 1:1 with no Land proxy on the executed path.
pub const Class_Stock: &str = "Stock";

/// Cell class: a shared Land Rust host owner implements the boundary.
pub const Class_NativeGlue: &str = "NativeGlue";

/// Cell class: the capability/feature/path is explicitly disabled with a
/// reason.
pub const Class_Disabled: &str = "Disabled";

/// Verification label of every static cell; runtime probes are deferred.
pub const Verification_Static: &str = "Static";

/// Owner label of every stock upstream cell (stock VS Code host workbench,
/// Node server, ServerNode extension host and ServerWS transport).
pub const Owner_Upstream: &str = "Upstream";

/// Owner label of an external service capability (the stock Node/Cocoon
/// `Tasks` service with `TierGate::External`).
pub const Owner_External: &str = "External";

/// The four extension command paths every variant must classify.
pub const Command_Paths: [&str; 4] = [
	"PaletteCommand",
	"ExtensionToWorkbenchCommand",
	"AwaitedResultCommand",
	"ExtensionDefinedCommand",
];

/// Whether a route Shell builds the Rest/Node server trees instead of the
/// Tauri/Mountain host tree (Browser and Node shells).
pub fn Is_Rest_Kind(Shell: &str) -> bool { matches!(Shell, "Browser" | "Node") }

/// Whether a route serves the stock upstream workbench/server path (Browser/
/// Node shells and the Server/RemoteWeb workbench routes): no Land Mountain
/// host owns the workbench capabilities on these routes.
pub fn Is_Stock_Route(Shell: &str, Workbench: &str) -> bool {
	Is_Rest_Kind(Shell) || matches!(Workbench, "Server" | "RemoteWeb")
}

/// The route-conditioned value of the stock `ServerNode` capability.
pub fn ServerNode_Value(Extension_Host: &str) -> &'static str {
	match Extension_Host {
		"ServerNode" => "ServerNode",

		_ => "Disabled",
	}
}

/// The route-conditioned value of the `ExtensionHost` capability (the active
/// extension host runtime: Land Cocoon Process relay, stock ServerNode or
/// WebWorker host, GroveWASM, or Disabled when the route selects none / Grove).
pub fn ExtensionHost_Value(Extension_Host: &str) -> &'static str {
	match Extension_Host {
		"ServerNode" => "ServerNode",

		"CocoonNode" | "CocoonInProcess" => "Process",

		"WebWorker" => "WebWorker",

		"GroveWASM" => "Disabled",

		_ => "Disabled",
	}
}

/// The route-conditioned value of the stock `ServerWS` capability.
pub fn ServerWS_Value(Transport: &str) -> &'static str {
	match Transport {
		"ServerWS" => "ServerWS",

		_ => "Disabled",
	}
}

/// The route-conditioned value of the `RemoteProcedureCall` capability.
pub fn RemoteProcedureCall_Value(Transport: &str) -> &'static str {
	match Transport {
		"VinegRPC" | "VinegRPCWeb" => "gRPC",

		_ => "Disabled",
	}
}

/// Apply the route-conditioned capability policy over a resolved capability
/// map.
pub fn Apply_Capabilities(
	Out: &mut BBTreeMap<String, String>,

	Extension_Host: &str,

	Transport: &str,
) {
	Out.insert(
		String::from("ExtensionHost"),
		String::from(ExtensionHost_Value(Extension_Host)),
	);

	Out.insert(
		String::from("ServerNode"),
		String::from(ServerNode_Value(Extension_Host)),
	);

	Out.insert(
		String::from("ServerWS"),
		String::from(ServerWS_Value(Transport)),
	);

	Out.insert(
		String::from("RemoteProcedureCall"),
		String::from(RemoteProcedureCall_Value(Transport)),
	);
}

/// The route-conditioned `Tier<Capability>` environment pairs of one route;
/// written into the profile environment so the baked env and the resolved
/// snapshot agree.
pub fn Environment_Pairs(
	Extension_Host: &str,

	Transport: &str,
) -> Vec<(&'static str, &'static str)> {
	vec![
		("TierExtensionHost", ExtensionHost_Value(Extension_Host)),
		("TierServerNode", ServerNode_Value(Extension_Host)),
		("TierServerWS", ServerWS_Value(Transport)),
		("TierRemoteProcedureCall", RemoteProcedureCall_Value(Transport)),
	]
}

/// One profile's typed capability cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityCell {
	pub Profile: String,

	pub Capability: String,

	pub Value: String,

	pub Class: &'static str,

	pub Owner: &'static str,

	pub Reason: String,

	pub Verification: &'static str,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,
}

/// One profile's typed feature cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureCell {
	pub Profile: String,

	pub Feature: String,

	pub Owner: &'static str,

	pub Strategy: &'static str,

	pub Availability: String,

	pub Class: &'static str,

	pub Reason: String,

	pub Verification: &'static str,
}

/// One profile's typed extension-command path cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandCell {
	pub Profile: String,

	pub Path: &'static str,

	pub Class: &'static str,

	pub Owner: &'static str,

	pub Reason: String,

	pub Verification: &'static str,

	pub ExtensionHost: String,
}

/// The derived route-conditioned cells for every resolved profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cells {
	pub Capabilities: Vec<CapabilityCell>,

	pub Features: Vec<FeatureCell>,

	pub Commands: Vec<CommandCell>,
}

/// Classify one capability cell from the route dimensions and its resolved
/// value.
///
/// # Errors
///
/// Returns a message when the capability name has no route policy rule or the
/// value is not one the route policy maps.
pub fn Capability_Cell(
	Shell: &str,

	Workbench: &str,

	Extension_Host: &str,

	Transport: &str,

	Name: &str,

	Value: &str,
) -> Result<(&'static str, &'static str, String), String> {
	let Rest = Is_Stock_Route(Shell, Workbench);

	if Value == "Disabled" {
		let Reason = match Name {
			"ServerNode" => {
				format!(
					"route ExtensionHost={Extension_Host}: stock upstream ServerNode extension host not selected; ExtensionHostWorker entry not selected here"
				)
			},

			"ServerWS" => {
				format!(
					"route transport={Transport}: stock upstream ServerWS server transport not selected"
				)
			},

			"RemoteProcedureCall" => {
				format!(
					"route transport={Transport}: Vine gRPC relay not selected; the stock route transport serves the route"
				)
			},

			"WebSocket" => {
				format!(
					"Land Mist WebSocket tier disabled (route transport={Transport}); the stock upstream server WebSocket is the separate ServerWS capability"
				)
			},

			"ExtensionHost" => {
				match Extension_Host {
					"GroveWASM" => {
						String::from(
							"GroveWASM extension host unavailable (Manifest ExtensionHostGrove unavailable; R6/R18 Disabled): extension->workbench, awaited results and extension-defined commands are Disabled; palette commands stay stock local workbench",
						)
					},

					"None" => {
						String::from(
							"route ExtensionHost=None: no extension host; extension->workbench, awaited results and extension-defined commands are N/A/Disabled; palette commands stay stock local workbench",
						)
					},

					_ => {
						format!(
							"route ExtensionHost={Extension_Host}: Land Cocoon Process relay not selected"
						)
					},
				}
			},

			_ => format!("route policy: capability {Name} resolves Disabled"),
		};

		return Ok((Class_Disabled, "None", Reason));
	}

	match Name {
		"ServerNode" => {
			match Value {
				"ServerNode" => {
					Ok((
						Class_Stock,
						Owner_Upstream,
						format!(
							"stock upstream ServerNode extension host on route ExtensionHost={Extension_Host}"
						),
					))
				},

				_ => {
					Err(format!(
						"route policy: ServerNode capability value `{Value}` is not classified"
					))
				},
			}
		},

		"ServerWS" => {
			match Value {
				"ServerWS" => {
					Ok((
						Class_Stock,
						Owner_Upstream,
						format!(
							"stock upstream ServerWS transport on route transport={Transport}"
						),
					))
				},

				_ => {
					Err(format!(
						"route policy: ServerWS capability value `{Value}` is not classified"
					))
				},
			}
		},

		"RemoteProcedureCall" => {
			Ok((
				Class_NativeGlue,
				"Vine",
				format!(
					"Vine gRPC host boundary over route transport={Transport}"
				),
			))
		},

		"WebSocket" => {
			match Value {
				"Mist" => {
					Ok((
						Class_NativeGlue,
						"Mist",
						format!(
							"Land Mist WebSocket transport tier (TierWebSocket={Value})"
						),
					))
				},

				"Mountain" => {
					Ok((
						Class_NativeGlue,
						"Mountain",
						format!(
							"Land Mountain WebSocket host boundary (TierWebSocket={Value})"
						),
					))
				},

				_ => {
					Err(format!(
						"route policy: WebSocket capability value `{Value}` is not classified"
					))
				},
			}
		},

		"ExtensionHost" => {
			match Value {
				"ServerNode" => {
					Ok((
						Class_Stock,
						Owner_Upstream,
						format!(
							"stock upstream ServerNode extension host selected by route ExtensionHost={Extension_Host}"
						),
					))
				},

				"Process" => {
					Ok((
						Class_NativeGlue,
						"Cocoon",
						format!(
							"Land Cocoon Process extension-host relay over the generated bridge (route ExtensionHost={Extension_Host})"
						),
					))
				},

				"WebWorker" => {
					Ok((
						Class_Stock,
						Owner_Upstream,
						format!(
							"stock upstream WebWorker extension host (extensionHostWorker.js in renderer/webview) selected by route ExtensionHost={Extension_Host}; stock/automatic pending packaged browser probe"
						),
					))
				},

				"GroveWASM" => {
					Ok((
						Class_NativeGlue,
						"Grove",
						format!(
							"GroveWASM extension host selected by route ExtensionHost={Extension_Host}"
						),
					))
				},

				_ => {
					Err(format!(
						"route policy: ExtensionHost capability value `{Value}` is not classified"
					))
				},
			}
		},

		_ => {
			if Rest {
				return Ok((
					Class_Stock,
					Owner_Upstream,
					format!(
						"stock upstream workbench/server path on Shell={Shell} Workbench={Workbench}: no Land Mountain/Cocoon host compiled for this capability"
					),
				));
			}

			match Name {
				"FileSystem" => {
					Ok((
						Class_NativeGlue,
						"Mountain",
						format!(
							"Land Mountain filesystem host boundary (TierFileSystem={Value})"
						),
					))
				},

				"FileWatcher" => {
					Ok((
						Class_NativeGlue,
						"Mountain",
						format!(
							"Land Mountain native file watcher backend (TierFileWatcher={Value})"
						),
					))
				},

				"SchemeAssets" => {
					Ok((
						Class_NativeGlue,
						"Mountain",
						format!(
							"Land Mountain serves the scheme assets on Shell={Shell} (TierSchemeAssets={Value})"
						),
					))
				},

				"FindFiles" => {
					Ok((
						Class_Stock,
						"Sky",
						format!(
							"upstream find-files shim in the Sky renderer (TierFindFiles={Value})"
						),
					))
				},

				"Glob" => {
					Ok((
						Class_Stock,
						"Sky",
						format!(
							"upstream VS Code glob shim (TierGlob={Value})"
						),
					))
				},

				"HTTPProxy" => {
					Ok((
						Class_Stock,
						"Wind",
						format!(
							"upstream HTTP proxy shim (TierHTTPProxy={Value})"
						),
					))
				},

				"Logger" => {
					Ok((
						Class_Stock,
						"Mist",
						format!(
							"upstream logger with Mist diagnostics owner (TierLogger={Value})"
						),
					))
				},

				"Clipboard" | "OpenExternal" | "IPC" | "Terminal" | "SCM"
				| "Debug" | "LanguageFeatures" | "Search" | "OutputChannel"
				| "NativeHost" | "TreeView" | "Storage" | "Model" | "Auth"
				| "Encryption" => {
					Ok((
						Class_NativeGlue,
						"Mountain",
						format!(
							"Land Mountain {Name} host boundary (Tier{Name}={Value})"
						),
					))
				},

				"Configuration" | "Diagnostics" | "DocumentMirror" => {
					Ok((
						Class_Stock,
						"Sky",
						format!(
							"upstream workbench {Name} shim in the Sky renderer (Tier{Name}={Value})"
						),
					))
				},

				"ExtensionActivation" | "ExtensionScan" | "ModuleCache" => {
					Ok((
						Class_Stock,
						"Cocoon",
						format!(
							"upstream extension-host {Name} shim in Cocoon (Tier{Name}={Value})"
						),
					))
				},

				"Telemetry" => {
					Ok((
						Class_Stock,
						"Mist",
						format!(
							"upstream telemetry shim with Mist diagnostics owner (TierTelemetry={Value})"
						),
					))
				},

				"Tasks" => {
					match Value {
						"Node" => {
							Ok((
								Class_Stock,
								Owner_External,
								format!(
									"stock external Tasks service in the Node/Cocoon extension host (TierTasks={Value})"
								),
							))
						},

						"Mountain" => {
							Ok((
								Class_NativeGlue,
								"Mountain",
								format!(
									"Land Mountain task host boundary (TierTasks={Value})"
								),
							))
						},

						"WebSocket" => {
							Ok((
								Class_Stock,
								"Mountain",
								format!(
									"stock Tasks shim over the WebSocket tier with the Mountain owner (TierTasks={Value})"
								),
							))
						},

						_ => {
							Err(format!(
								"route policy: Tasks capability value `{Value}` is not classified"
							))
						},
					}
				},

				_ => {
					Err(format!(
						"route policy: no cell rule for capability `{Name}` on Shell={Shell}"
					))
				},
			}
		},
	}
}

/// The route-conditioned host class and owner of one capability value, used by
/// `FeatureCore::ProfileSurfaces` instead of the static service plan. A stock
/// cell with `Owner_External` (`Tasks=Node`) reports `Host_External`, matching
/// `FeatureCore::Service::Host_Of`/`Owner_For_Value`.
///
/// # Errors
///
/// Returns the `Capability_Cell` refusal for an unclassified capability/value.
pub fn Host_Owner(
	Shell: &str,

	Workbench: &str,

	Extension_Host: &str,

	Transport: &str,

	Name: &str,

	Value: &str,
) -> Result<(&'static str, &'static str), String> {
	let (Class, Owner, _) = Capability_Cell(
		Shell,
		Workbench,
		Extension_Host,
		Transport,
		Name,
		Value,
	)?;

	let Host = if Class == Class_Stock {
		if Owner == Owner_External {
			::FeatureCore::Service::Host_External
		} else {
			::FeatureCore::Service::Host_Stock
		}
	} else if Class == Class_NativeGlue {
		::FeatureCore::Service::Host_Rust
	} else if Class == Class_Disabled {
		::FeatureCore::Service::Host_Disabled
	} else {
		return Err(format!("route policy: unknown class `{Class}`"));
	};

	Ok((Host, Owner))
}

fn Known_Feature_Owner(Owner: &str) -> bool {
	Registry::Manifest::Owners::Const.iter().any(|(Each, _)| *Each == Owner)
}

fn Feature_Row_Of(
	Snapshot: &::FeatureCore::Model::SnapshotFeature,
) -> Option<&'static FeatureRow> {
	Registry::Feature::Find_Of::Fn(&Snapshot.Owner, &Snapshot.ID)
		.or_else(|| Registry::Feature::Find::Fn(&Snapshot.ID))
}

/// Classify one profile feature cell from its snapshot row and route Shell.
///
/// # Errors
///
/// Returns a message when the feature row is missing or its owner is not a
/// declared owning crate (a missing owner is a gate failure, not an empty
/// cell).
pub fn Feature_Cell(
	Shell: &str,

	Workbench: &str,

	Snapshot: &::FeatureCore::Model::SnapshotFeature,
) -> Result<(&'static str, &'static str, String), String> {
	let Row = Feature_Row_Of(Snapshot).ok_or_else(|| {
		format!(
			"route policy: feature `{}` is not in the registry",
			Snapshot.ID
		)
	})?;

	if Row.Owner.trim().is_empty() || !Known_Feature_Owner(Row.Owner) {
		return Err(format!(
			"route policy: feature `{}` has missing or unknown owner `{}`",
			Row.ID, Row.Owner
		));
	}

	if Snapshot.Enabled && Snapshot.Reachable {
		let Stock = matches!(
			Row.Strategy,
			Strategy::UpstreamTypeScriptShim | Strategy::Extension
		);

		if Stock {
			let Owner = if Is_Stock_Route(Shell, Workbench) {
				Owner_Upstream
			} else {
				Row.Owner
			};

			return Ok((
				Class_Stock,
				Owner,
				format!(
					"strategy={}; availability={}",
					Row.Strategy.Key(),
					Snapshot.Availability.Key()
				),
			));
		}

		return Ok((
			Class_NativeGlue,
			Row.Owner,
			format!(
				"strategy={}; availability={:?}",
				Row.Strategy.Key(),
				Snapshot.Availability
			),
		));
	}

	let Reason = if Snapshot.Reason.trim().is_empty() {
		String::from("not enabled/reachable for this profile")
	} else {
		Snapshot.Reason.clone()
	};

	Ok((Class_Disabled, "None", Reason))
}

/// Classify one extension command path cell from the route extension host.
pub fn Command_Cell(
	Extension_Host: &str,

	Path: &str,
) -> (&'static str, &'static str, String) {
	match Path {
		"PaletteCommand" => {
			(
				Class_Stock,
				Owner_Upstream,
				String::from("stock local workbench palette command execution"),
			)
		},

		_ => {
			match Extension_Host {
				"ServerNode" => {
					(
						Class_Stock,
						Owner_Upstream,
						String::from(
							"stock upstream ServerNode extension host; stock command dispatch on the server-served route",
						),
					)
				},

				"CocoonNode" | "CocoonInProcess" => {
					(
						Class_NativeGlue,
						"Cocoon",
						format!(
							"stock extension host through the Cocoon bridge/generated relay (route ExtensionHost={Extension_Host})"
						),
					)
				},

				"WebWorker" => {
					(
						Class_Stock,
						Owner_Upstream,
						String::from(
							"stock upstream WebWorker extension host (extensionHostWorker.js in renderer/webview); stock/automatic pending packaged browser probe",
						),
					)
				},

				"GroveWASM" => {
					(
						Class_Disabled,
						"None",
						String::from(
							"GroveWASM extension host unavailable (Manifest ExtensionHostGrove unavailable; R6/R18 Disabled): extension->workbench, awaited results and extension-defined commands are Disabled; palette commands stay stock local workbench",
						),
					)
				},

				_ => {
					(
						Class_Disabled,
						"None",
						String::from(
							"route ExtensionHost=None: no extension host; extension->workbench, awaited results and extension-defined commands are N/A/Disabled; palette commands stay stock local workbench",
						),
					)
				},
			}
		},
	}
}

/// Derive every typed cell for every resolved profile.
///
/// # Errors
///
/// Returns a message on an unknown capability, feature, owner, value or route
/// dimension; no cell is silently omitted.
pub fn Cells(Profiles: &[FeatureSnapshot]) -> Result<Cells, String> {
	let mut Capabilities: Vec<CapabilityCell> = Vec::new();

	let mut Features: Vec<FeatureCell> = Vec::new();

	let mut Commands: Vec<CommandCell> = Vec::new();

	for Profile in Profiles {
		for Capability in Registry::Capability::Capabilities::Fn() {
			let Value = Profile
				.Capabilities
				.get(Capability.Name)
				.cloned()
				.unwrap_or_else(|| Capability.Default.to_string());

			if !Capability.Values.iter().any(|Each| *Each == Value.as_str()) {
				return Err(format!(
					"profile {}: capability {} value `{}` is not an allowed value",
					Profile.Profile, Capability.Name, Value
				));
			}

			let (Class, Owner, Reason) = Capability_Cell(
				&Profile.Shell,
				&Profile.Workbench,
				&Profile.ExtensionHost,
				&Profile.Transport,
				Capability.Name,
				&Value,
			)
			.map_err(|Each| format!("profile {}: {Each}", Profile.Profile))?;

			Capabilities.push(CapabilityCell {
				Profile: Profile.Profile.clone(),

				Capability: Capability.Name.to_string(),

				Value,

				Class,

				Owner,

				Reason,

				Verification: Verification_Static,

				Shell: Profile.Shell.clone(),

				Workbench: Profile.Workbench.clone(),

				ExtensionHost: Profile.ExtensionHost.clone(),

				Transport: Profile.Transport.clone(),
			});
		}

		for Snapshot in &Profile.Features {
			let Row = Feature_Row_Of(Snapshot).ok_or_else(|| {
				format!(
					"profile {}: feature `{}` is not in the registry",
					Profile.Profile, Snapshot.ID
				)
			})?;

			let (Class, Owner, Reason) =
				Feature_Cell(&Profile.Shell, &Profile.Workbench, Snapshot)
					.map_err(|Each| {
						format!("profile {}: {Each}", Profile.Profile)
					})?;

			Features.push(FeatureCell {
				Profile: Profile.Profile.clone(),

				Feature: Row.ID.to_string(),

				Owner,

				Strategy: Row.Strategy.Key(),

				Availability: Snapshot.Availability.Key().to_string(),

				Class,

				Reason,

				Verification: Verification_Static,
			});
		}

		for Path in Command_Paths {
			let (Class, Owner, Reason) =
				Command_Cell(&Profile.ExtensionHost, Path);

			Commands.push(CommandCell {
				Profile: Profile.Profile.clone(),

				Path,

				Class,

				Owner,

				Reason,

				Verification: Verification_Static,

				ExtensionHost: Profile.ExtensionHost.clone(),
			});
		}
	}

	Ok(Cells { Capabilities, Features, Commands })
}

fn Known_Dimension(Values: &[&str], Value: &str) -> bool {
	Values.iter().any(|Each| *Each == Value)
}

/// One profile's capability claims over its route dimensions, shared by the
/// profile-surface matrix and the feature-matrix gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
	pub Profile: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Capabilities: Vec<(String, String)>,
}

/// Findings for one set of capability claims compared against route dimensions.
pub fn Claim_Problems(Claims: &[Claim]) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	for Claim in Claims {
		for (Label, Value, Canonical) in [
			(
				"Shell",
				Claim.Shell.as_str(),
				&Common::Domain::Route::Dimensions::Shells[..],
			),
			(
				"Workbench",
				Claim.Workbench.as_str(),
				&Common::Domain::Route::Dimensions::Workbenches[..],
			),
			(
				"ExtensionHost",
				Claim.ExtensionHost.as_str(),
				&Common::Domain::Route::Dimensions::ExtensionHosts[..],
			),
			(
				"Transport",
				Claim.Transport.as_str(),
				&Common::Domain::Route::Dimensions::Transports[..],
			),
		] {
			if !Known_Dimension(Canonical, Value) {
				Findings.push(format!(
					"capability-route-truth: profile {} has unknown route {Label}={Value}",
					Claim.Profile
				));
			}
		}

		for Capability in Registry::Capability::Capabilities::Fn() {
			if !Claim
				.Capabilities
				.iter()
				.any(|(Name, _)| Name == Capability.Name)
			{
				Findings.push(format!(
					"capability-route-truth: profile {} is missing capability cell {}",
					Claim.Profile, Capability.Name
				));
			}
		}

		for (Name, Value) in &Claim.Capabilities {
			let Capability: Option<&CapabilityRow> =
				Registry::Capability::Find::Fn(Name);

			let Some(Capability) = Capability else {
				Findings.push(format!(
					"capability-route-truth: profile {} claims unknown capability `{Name}`",
					Claim.Profile
				));

				continue;
			};

			if !Capability.Values.iter().any(|Each| *Each == Value.as_str()) {
				Findings.push(format!(
					"capability-route-truth: profile {} capability {Name}={Value} is not an allowed value",

					Claim.Profile
				));

				continue;
			}

			let Expected = match Capability.Name {
				"ExtensionHost" => {
					Some(ExtensionHost_Value(&Claim.ExtensionHost))
				},

				"ServerNode" => Some(ServerNode_Value(&Claim.ExtensionHost)),

				"ServerWS" => Some(ServerWS_Value(&Claim.Transport)),

				"RemoteProcedureCall" => {
					Some(RemoteProcedureCall_Value(&Claim.Transport))
				},

				_ => None,
			};

			if let Some(Expected) = Expected {
				if Value.as_str() != Expected {
					Findings.push(format!(
						"capability-claim-route-mismatch: profile {} {Name}={Value} but route ExtensionHost={} Transport={} requires {Expected}",

						Claim.Profile, Claim.ExtensionHost, Claim.Transport
					));
				}
			}

			match Capability_Cell(
				&Claim.Shell,
				&Claim.Workbench,
				&Claim.ExtensionHost,
				&Claim.Transport,
				Capability.Name,
				Value,
			) {
				Ok((Class, Owner, Reason)) => {
					if Class != Class_Stock
						&& Class != Class_NativeGlue
						&& Class != Class_Disabled
					{
						Findings.push(format!(
							"capability-route-truth: profile {} {Name} has unknown class `{Class}`",
							Claim.Profile
						));
					}

					if Class == Class_Disabled && Reason.trim().is_empty() {
						Findings.push(format!(
							"capability-route-truth: profile {} {Name} is Disabled without a reason",
							Claim.Profile
						));
					}

					if Class != Class_Disabled
						&& (Owner.trim().is_empty() || Owner == "None")
					{
						Findings.push(format!(
							"capability-route-truth: profile {} {Name} has no owner",
							Claim.Profile
						));
					}

					if Is_Stock_Route(&Claim.Shell, &Claim.Workbench)
						&& Claim.Workbench != "None"
						&& Capability.Name != "ExtensionHost"
						&& Class == Class_NativeGlue
					{
						Findings.push(format!(
							"capability-route-truth: profile {} {Name}={Value} claims Land native glue on Rest-kind Shell={} (must be Stock upstream or Disabled)",

							Claim.Profile, Claim.Shell
						));
					}
				},

				Err(Why) => {
					Findings.push(format!(
						"capability-route-truth: profile {}: {Why}",
						Claim.Profile
					))
				},
			}
		}
	}

	Findings
}

/// Validate a list of resolved profiles: cell coverage, route-conditioned
/// claims, closed classes, disabled reasons and known owners.
pub fn Problems(Profiles: &[FeatureSnapshot]) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	for Row in Registry::Feature::Features::Fn() {
		if Row.Owner.trim().is_empty() || !Known_Feature_Owner(Row.Owner) {
			Findings.push(format!(
				"route-conditioned-cells: feature {} has missing or unknown owner `{}`",
				Row.ID, Row.Owner
			));

			continue;
		}

		if !matches!(
			Row.Strategy,
			Strategy::UpstreamTypeScriptShim
				| Strategy::RustNativeHostBoundary
				| Strategy::RustNativePerformance
				| Strategy::Cocoon
				| Strategy::Extension
				| Strategy::TauriCommand
				| Strategy::OS
		) {
			Findings.push(format!(
				"route-conditioned-cells: feature {} has unknown strategy",
				Row.ID
			));
		}
	}

	let Claims: Vec<Claim> = Profiles
		.iter()
		.map(|Profile| {
			Claim {
				Profile: Profile.Profile.clone(),

				Shell: Profile.Shell.clone(),

				Workbench: Profile.Workbench.clone(),

				ExtensionHost: Profile.ExtensionHost.clone(),

				Transport: Profile.Transport.clone(),

				Capabilities: Profile
					.Capabilities
					.iter()
					.map(|(Name, Value)| (Name.clone(), Value.clone()))
					.collect(),
			}
		})
		.collect();

	Findings.extend(Claim_Problems(&Claims));

	match Cells(Profiles) {
		Ok(Cells) => {
			let Capability_Count = Registry::Capability::Capabilities::Fn().len();

			let Feature_Count = Registry::Feature::Features::Fn().len();

			for Profile in Profiles {
				let Cap_Total = Cells
					.Capabilities
					.iter()
					.filter(|Each| Each.Profile == Profile.Profile)
					.count();

				if Cap_Total != Capability_Count {
					Findings.push(format!(
						"route-conditioned-cells: profile {} has {Cap_Total} capability cells, expected {Capability_Count}",

						Profile.Profile
					));
				}

				let Feature_Total = Cells
					.Features
					.iter()
					.filter(|Each| Each.Profile == Profile.Profile)
					.count();

				if Feature_Total != Feature_Count {
					Findings.push(format!(
						"route-conditioned-cells: profile {} has {Feature_Total} feature cells, expected {Feature_Count}",

						Profile.Profile
					));
				}

				let Command_Total = Cells
					.Commands
					.iter()
					.filter(|Each| Each.Profile == Profile.Profile)
					.count();

				if Command_Total != Command_Paths.len() {
					Findings.push(format!(
						"route-conditioned-cells: profile {} has {Command_Total} command cells, expected {}",

						Profile.Profile,

						Command_Paths.len()
					));
				}
			}

			for Cell in &Cells.Capabilities {
				if Cell.Class != Class_Stock
					&& Cell.Class != Class_NativeGlue
					&& Cell.Class != Class_Disabled
				{
					Findings.push(format!(
						"route-conditioned-cells: profile {} capability {} has unknown class `{}`",

						Cell.Profile, Cell.Capability, Cell.Class
					));
				}

				if Cell.Class == Class_Disabled {
					if Cell.Owner != "None" || Cell.Reason.trim().is_empty() {
						Findings.push(format!(
							"route-conditioned-cells: profile {} capability {} is Disabled without owner None and a reason",

							Cell.Profile, Cell.Capability
						));
					}
				} else if Cell.Owner.trim().is_empty() || Cell.Owner == "None" {
					Findings.push(format!(
						"route-conditioned-cells: profile {} capability {} has no owner",
						Cell.Profile, Cell.Capability
					));
				}

				if Cell.Verification.trim().is_empty() {
					Findings.push(format!(
						"route-conditioned-cells: profile {} capability {} has no verification",
						Cell.Profile, Cell.Capability
					));
				}
			}

			for Cell in &Cells.Features {
				if Cell.Class != Class_Stock
					&& Cell.Class != Class_NativeGlue
					&& Cell.Class != Class_Disabled
				{
					Findings.push(format!(
						"route-conditioned-cells: profile {} feature {} has unknown class `{}`",
						Cell.Profile, Cell.Feature, Cell.Class
					));
				}

				if Cell.Class == Class_Disabled && Cell.Reason.trim().is_empty()
				{
					Findings.push(format!(
						"route-conditioned-cells: profile {} feature {} is Disabled without a reason",

						Cell.Profile, Cell.Feature
					));
				}

				if Cell.Class != Class_Disabled
					&& (Cell.Owner.trim().is_empty() || Cell.Owner == "None")
				{
					Findings.push(format!(
						"route-conditioned-cells: profile {} feature {} has no owner",
						Cell.Profile, Cell.Feature
					));
				}
			}

			for Cell in &Cells.Commands {
				if Cell.Class == Class_Disabled && Cell.Reason.trim().is_empty()
				{
					Findings.push(format!(
						"route-conditioned-cells: profile {} command path {} is Disabled without a reason",

						Cell.Profile, Cell.Path
					));
				}

				if Cell.Class != Class_Disabled
					&& (Cell.Owner.trim().is_empty() || Cell.Owner == "None")
				{
					Findings.push(format!(
						"route-conditioned-cells: profile {} command path {} has no owner",
						Cell.Profile, Cell.Path
					));
				}
			}
		},

		Err(Why) => Findings.push(format!("route-conditioned-cells: {Why}")),
	}

	Findings
}

/// Validate one profile-surface matrix's capability claims against route
/// dimensions without rebuilding the snapshot set.
pub fn Matrix_Problems(
	Profiles: &[super::ProfileSurfaces::ProfileRow],
) -> Vec<String> {
	let Claims: Vec<Claim> = Profiles
		.iter()
		.map(|Row| {
			Claim {
				Profile: Row.Profile.clone(),

				Shell: Row.Shell.clone(),

				Workbench: Row.Workbench.clone(),

				ExtensionHost: Row.ExtensionHost.clone(),

				Transport: Row.Transport.clone(),

				Capabilities: Row
					.Capabilities
					.iter()
					.map(|Each| (Each.Name.clone(), Each.Value.clone()))
					.collect(),
			}
		})
		.collect();

	Claim_Problems(&Claims)
}

/// One-line summary of a derived cell set.
pub fn Summary(Cells: &Cells) -> String {
	format!(
		"route-cells capabilities={} features={} commands={}",
		Cells.Capabilities.len(),
		Cells.Features.len(),
		Cells.Commands.len()
	)
}
