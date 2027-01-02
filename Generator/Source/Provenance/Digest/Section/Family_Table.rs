//! # Provenance::Digest::Section::Family_Table: canonical bytes of one typed Store family table

/// Canonical bytes of one typed `Store` family table named by its
/// `Target/Knowledge.redb#<Family>.<Table>` ledger selector: the JSON row
/// array its typed `Store::<Family>::<Table>::Read` reader returns, the
/// same canonical row encoding `ContributionGraph::Facts::Store_Rows` uses
/// for the contribution tables. `None` when the selector names no typed
/// family table resolved here.
pub(super) fn Fn(
	Store: &Path,

	Section: &str,
) -> Option<Result<Vec<u8>, String>> {
	let Bytes = match Section {
		"Build.Freeze" => JSON_Rows(Store::Build::Freeze::Read(Store)),

		"Build.Lock" => JSON_Rows(Store::Build::Lock::Read(Store)),

		"Build.Plan" => JSON_Rows(Store::Build::Plan::Read(Store)),

		"Contract.Capability" => {
			JSON_Rows(Store::Contract::Capability::Read(Store))
		},

		"Contract.Channel" => JSON_Rows(Store::Contract::Channel::Read(Store)),

		"Contract.Command" => JSON_Rows(Store::Contract::Command::Read(Store)),

		"Contract.Composition" => {
			JSON_Rows(Store::Contract::Composition::Read(Store))
		},

		"Contract.Condition" => {
			JSON_Rows(Store::Contract::Condition::Read(Store))
		},

		"Contract.Proxy" => JSON_Rows(Store::Contract::Proxy::Read(Store)),

		"Contract.Route" => JSON_Rows(Store::Contract::Route::Read(Store)),

		"Contract.Schema" => JSON_Rows(Store::Contract::Schema::Read(Store)),

		"Contract.Selection" => {
			JSON_Rows(Store::Contract::Selection::Read(Store))
		},

		"Contract.Service" => JSON_Rows(Store::Contract::Service::Read(Store)),

		"Flow.Connection" => JSON_Rows(Store::Flow::Connection::Read(Store)),

		"Flow.Hook" => JSON_Rows(Store::Flow::Hook::Read(Store)),

		"Flow.Rail" => JSON_Rows(Store::Flow::Rail::Read(Store)),

		"Interface.Boundary" => {
			JSON_Rows(Store::Interface::Boundary::Read(Store))
		},

		"Interface.Extension" => {
			JSON_Rows(Store::Interface::Extension::Read(Store))
		},

		"Interface.ExtensionPoint" => {
			JSON_Rows(Store::Interface::ExtensionPoint::Read(Store))
		},

		"Interface.Host" => JSON_Rows(Store::Interface::Host::Read(Store)),

		"Interface.Host.Declaration.Entry" => {
			JSON_Rows(Store::Interface::Host::Declaration::Entry::Read(Store))
		},

		"Inventory.Keybinding" => {
			JSON_Rows(Store::Inventory::Keybinding::Read(Store))
		},

		"Inventory.Menu" => JSON_Rows(Store::Inventory::Menu::Read(Store)),

		"Inventory.Surface" => {
			JSON_Rows(Store::Inventory::Surface::Read(Store))
		},

		"Knowledge.Concept" => {
			JSON_Rows(Store::Knowledge::Concept::Read(Store))
		},

		"Knowledge.Mined" => JSON_Rows(Store::Knowledge::Mined::Read(Store)),

		"Lifecycle.Event" => JSON_Rows(Store::Lifecycle::Event::Read(Store)),

		"Lifecycle.StateFamily" => {
			JSON_Rows(Store::Lifecycle::StateFamily::Read(Store))
		},

		"Lifecycle.Terminal" => {
			JSON_Rows(Store::Lifecycle::Terminal::Read(Store))
		},

		"Projection.Column" => {
			JSON_Rows(Store::Projection::Column::Read(Store))
		},

		"Projection.Consumer" => {
			JSON_Rows(Store::Projection::Consumer::Read(Store))
		},

		"Projection.Filter" => {
			JSON_Rows(Store::Projection::Filter::Read(Store))
		},

		"Projection.Index" => JSON_Rows(Store::Projection::Index::Read(Store)),

		"Projection.Listener" => {
			JSON_Rows(Store::Projection::Listener::Read(Store))
		},

		"Projection.Requirement" => {
			JSON_Rows(Store::Projection::Requirement::Read(Store))
		},

		"Projection.Subscription" => {
			JSON_Rows(Store::Projection::Subscription::Read(Store))
		},

		"Projection.View" => JSON_Rows(Store::Projection::View::Read(Store)),

		"Upstream.Constant" => {
			JSON_Rows(Store::Upstream::Constant::Read(Store))
		},

		"Upstream.EffectClaim" => {
			JSON_Rows(Store::Upstream::EffectClaim::Read(Store))
		},

		"Upstream.FactScan" => {
			JSON_Rows(Store::Upstream::FactScan::Read(Store))
		},

		"Upstream.FactSnapshot" => {
			JSON_Rows(Store::Upstream::FactSnapshot::Read(Store))
		},

		"Upstream.LifecyclePhase" => {
			JSON_Rows(Store::Upstream::LifecyclePhase::Read(Store))
		},

		"Upstream.PromptLocation" => {
			JSON_Rows(Store::Upstream::PromptLocation::Read(Store))
		},

		"Upstream.VSCodeAPI" => {
			JSON_Rows(Store::Upstream::VSCodeAPI::Read(Store))
		},

		"Upstream.VSCodeDTS" => {
			JSON_Rows(Store::Upstream::VSCodeDTS::Read(Store))
		},

		"Upstream.VSCodeDTSSurface" => {
			JSON_Rows(Store::Upstream::VSCodeDTSSurface::Read(Store))
		},

		_ => return None,
	};

	Some(Bytes)
}

use crate::Provenance::Digest::Section::JSON_Rows::Fn as JSON_Rows;
use std::path::Path;
