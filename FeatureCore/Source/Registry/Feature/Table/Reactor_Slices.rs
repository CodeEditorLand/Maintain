//! # FeatureCore::Registry::Feature::Table::Reactor_Slices: the authored Reactor slices (opt-in migration gates) feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod ReactorTerminal;

pub mod ReactorConfiguration;

pub mod ReactorCommands;

pub mod ReactorRegistry;

pub mod ReactorWorkspaceState;

pub mod ReactorOutput;

pub mod ReactorExtensionLock;

pub mod ReactorDocuments;

pub mod ReactorUIState;

pub mod ReactorDiagnostics;

pub mod ReactorKeybindings;

pub mod ReactorDecorations;

pub mod ReactorRuntime;

pub mod ReactorSessions;

pub mod ReactorLanes;

pub mod ReactorSearch;

pub mod ReactorTerminalFanout;

pub mod ReactorTauriFanout;

pub mod ReactorTasks;

pub mod ReactorNavigation;

pub mod ReactorDebug;

pub mod ReactorTerminalState;

pub mod ReactorWindSync;

pub mod ReactorCapabilities;

pub mod ReactorCoverage;

pub mod ReactorBestEffort;

pub mod ReactorParity;

pub mod ReactorSchema;

pub mod ReactorConformance;

pub mod ReactorRPC;

pub mod ReactorProviders;

pub mod ReactorLifecycle;

pub mod ReactorTestProvider;

pub mod ReactorSurfaceState;

pub mod ReactorCodecs;

pub mod ReactorObservation;

pub mod ReactorExtensionState;

pub mod ReactorMainThread;

pub mod ReactorExtensionMetadata;

pub mod ReactorMementos;

pub mod ReactorDomainCommands;

pub mod ReactorNotificationProgress;

pub mod ReactorGitProcess;

pub mod ReactorBuild;

pub mod ReactorBackend;
