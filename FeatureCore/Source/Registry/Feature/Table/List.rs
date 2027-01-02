//! # FeatureCore::Registry::Feature::Table::List: every authored feature row in canonical order
//!
//! ## Contract
//!
//! - `Const: &[FeatureRow]`: every authored feature row in the canonical category
//!   and authored order (Unified_Core, Route_Gates, Default_Members, Opt_In,
//!   Reactor_Slices, Rest, Maintain, Air).
//!
//! ## Limits
//!
//! - Assembly only; each row lives in its one-export leaf.

pub const Const: &[FeatureRow] = &[
	super::Unified_Core::FeatureCore::Const,

	super::Route_Gates::RouteServer::Const,

	super::Route_Gates::RouteWindow::Const,

	super::Route_Gates::RouteEmbedded::Const,

	super::Route_Gates::RouteIPC::Const,

	super::Route_Gates::RouteCocoon::Const,

	super::Route_Gates::DevLog::Const,

	super::Default_Members::ExtensionHostCocoon::Const,

	super::Default_Members::AirIntegration::Const,

	super::Default_Members::terminals::Const,

	super::Default_Members::Surface_Generated::Const,

	super::Default_Members::Surface_Override::Const,

	super::Opt_In::Debug::Const,

	super::Opt_In::DebugREPL::Const,

	super::Opt_In::ResearchPreview::Const,

	super::Opt_In::PluginFS::Const,

	super::Opt_In::MistDNS::Const,

	super::Opt_In::MistWebSocket::Const,

	super::Opt_In::TauriProfileACL::Const,

	super::Opt_In::TauriUpdater::Const,

	super::Opt_In::trace::Const,

	super::Opt_In::Telemetry::Const,

	super::Opt_In::Test::Const,

	super::Reactor_Slices::ReactorTerminal::Const,

	super::Reactor_Slices::ReactorConfiguration::Const,

	super::Reactor_Slices::ReactorCommands::Const,

	super::Reactor_Slices::ReactorRegistry::Const,

	super::Reactor_Slices::ReactorWorkspaceState::Const,

	super::Reactor_Slices::ReactorOutput::Const,

	super::Reactor_Slices::ReactorExtensionLock::Const,

	super::Reactor_Slices::ReactorDocuments::Const,

	super::Reactor_Slices::ReactorUIState::Const,

	super::Reactor_Slices::ReactorDiagnostics::Const,

	super::Reactor_Slices::ReactorKeybindings::Const,

	super::Reactor_Slices::ReactorDecorations::Const,

	super::Reactor_Slices::ReactorRuntime::Const,

	super::Reactor_Slices::ReactorSessions::Const,

	super::Reactor_Slices::ReactorLanes::Const,

	super::Reactor_Slices::ReactorSearch::Const,

	super::Reactor_Slices::ReactorTerminalFanout::Const,

	super::Reactor_Slices::ReactorTauriFanout::Const,

	super::Reactor_Slices::ReactorTasks::Const,

	super::Reactor_Slices::ReactorNavigation::Const,

	super::Reactor_Slices::ReactorDebug::Const,

	super::Reactor_Slices::ReactorTerminalState::Const,

	super::Reactor_Slices::ReactorWindSync::Const,

	super::Reactor_Slices::ReactorCapabilities::Const,

	super::Reactor_Slices::ReactorCoverage::Const,

	super::Reactor_Slices::ReactorBestEffort::Const,

	super::Reactor_Slices::ReactorParity::Const,

	super::Reactor_Slices::ReactorSchema::Const,

	super::Reactor_Slices::ReactorConformance::Const,

	super::Reactor_Slices::ReactorRPC::Const,

	super::Reactor_Slices::ReactorProviders::Const,

	super::Reactor_Slices::ReactorLifecycle::Const,

	super::Reactor_Slices::ReactorTestProvider::Const,

	super::Reactor_Slices::ReactorSurfaceState::Const,

	super::Reactor_Slices::ReactorCodecs::Const,

	super::Reactor_Slices::ReactorObservation::Const,

	super::Reactor_Slices::ReactorExtensionState::Const,

	super::Reactor_Slices::ReactorMainThread::Const,

	super::Reactor_Slices::ReactorExtensionMetadata::Const,

	super::Reactor_Slices::ReactorMementos::Const,

	super::Reactor_Slices::ReactorDomainCommands::Const,

	super::Reactor_Slices::ReactorNotificationProgress::Const,

	super::Reactor_Slices::ReactorGitProcess::Const,

	super::Reactor_Slices::ReactorBuild::Const,

	super::Reactor_Slices::ReactorBackend::Const,

	super::Rest::RestReactorBuild::Const,

	super::Rest::TestStage::Const,

	super::Rest::Console::Const,

	super::Rest::FactScanCacheTest::Const,

	super::Maintain::Reactor::Const,

	super::Maintain::TestStage::Const,

	super::Maintain::Query::Const,

	super::Air::ReactorIndexing::Const,

	super::Air::MistDNS::Const,

	super::Air::appimage::Const,

	super::Air::deb::Const,

	super::Air::rpm::Const,

];

use crate::Model::FeatureRow;
