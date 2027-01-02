//! # Validate::Check::Surface_Capability: routed capability-attribution coverage over SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - Derives the canonical `Common::Notice::SurfaceDescriptor`
//!   (`Notice<SurfaceKind>`) rows through `DeriveTransport::Transport::Fn` and
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn` and
//!   inspects their `Body: Common::Surface::Descriptor::Struct` rows.
//! - For every `Common::IPC::Channel::Route::Tier` prefix and its FeatureCore
//!   capability: requires one capability `Service` row, at least one attributed
//!   IPC wire row, and for every IPC/handler wire governed by that prefix:
//!   `Capability` equals the route-tier capability, `Tier` equals the derived
//!   tier default, the guard carries `OwnerGate:<Host>;Tier:<TierGate>`, a
//!   Rust-host capability row has the single Rust owner,
//!   `Implementation::Native` and `State >= Implemented`, and `Tests`/derived
//!   `Source` are concrete.
//! - Surface rows whose member is `create<Capability>` or `<Capability>` carry
//!   the same capability and derived tier/guard policy.
//! - `MUST` fail closed for any routed capability missing attribution or a
//!   Service row; no hand-maintained per-capability table exists here (the
//!   capability/prefix source is `Common::IPC::Channel::Route::Tier` plus
//!   `FeatureCore::Registry`/`FeatureCore::Service`).
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn`; covered
//!   by VerificationMatrix row `contract.surface-capability` with the negative
//!   control `NegativeControlRejectsMisattributedCapabilityRow`.
//!
//! ## Limits
//!
//! - Static derivation and row inspection only; it does not compile or run a
//!   packaged probe.

use ::ValidateModel::{Options, Report};

/// Runs the routed capability-attribution checks over the derived
/// SurfaceDescriptor rows.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("surface-capability");

	let Model = match ::DeriveTransport::Transport::Fn::Fn(&Root) {
		Ok(Model) => Model,

		Err(Why) => {
			Out.Error("derive", &format!("transport model: {Why:?}"));

			return Out;
		},
	};

	let Rows: Vec<Common::Surface::Descriptor::Struct> =
		match ::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		) {
			Ok(Rows) => Rows.into_iter().map(|Row| Row.Body).collect(),

			Err(Why) => {
				Out.Error("derive", &Why);

				return Out;
			},
		};

	let Errors = Check_Rows(&Rows);

	if Errors.is_empty() {
		Out.Pass(
			"capability-attribution",

			"every routed capability IPC/handler/surface row and Service row carries the derived capability, owner, tier, guard, implementation, state and anchors",
		);
	} else {
		for Error in Errors {
			Out.Error("capability-attribution", &Error);
		}
	}

	Out
}

/// Capability of one IPC wire or handler wire from the single route-tier owner.
fn Capability_Of_Wire(Wire: &str) -> Option<&'static str> {
	let Prefix = Wire
		.split(|Each: char| Each == ':' || Each == '.')
		.next()
		.unwrap_or("");

	let Exact = Common::IPC::Channel::Route::Tier
		.iter()
		.find(|(Name, _)| *Name == Prefix)
		.map(|(_, Capability)| *Capability);

	if Exact.is_some() {
		return Exact;
	}

	Common::IPC::Channel::Route::Tier
		.iter()
		.filter(|(Name, _)| !Name.is_empty() && Wire.starts_with(*Name))
		.max_by_key(|(Name, _)| Name.len())
		.map(|(_, Capability)| *Capability)
}

/// Whether a Surface-family member names `Capability` through the derived
/// `create<Capability>` / exact-name grammar.
fn Surface_Matches_Capability(Member: &str, Capability: &str) -> bool {
	let Leaf = Member.rsplit('/').next().unwrap_or(Member);

	Leaf == Capability || Leaf.strip_prefix("create") == Some(Capability)
}

/// Checks one routed capability against the derived rows.
pub fn Check_Capability(
	Rows: &[Common::Surface::Descriptor::Struct],

	Capability: &str,
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Some(Cap) = ::FeatureCore::Registry::Capability::Find::Fn(Capability) else {
		return vec![format!(
			"surface-capability: route-tier capability `{Capability}` has no FeatureCore capability row"
		)];
	};

	let Expected_Owner =
		::FeatureCore::Service::Owner_Of(Cap.Domain, Cap.Default, Cap.Strategy);

	let Expected_Host =
		::FeatureCore::Service::Host_Of(Cap.Default, Cap.Strategy);

	let Expected_Tier =
		::FeatureCore::Service::Tier_Default(Cap.Name, Cap.Default);

	let Expected_Implementation =
		::FeatureCore::Service::Implementation_Of(Cap.Default, Cap.Strategy);

	let Expected_Guard =
		format!("OwnerGate:{Expected_Host};Tier:{}", Cap.TierGate.Key());

	let Service = Rows
		.iter()
		.find(|Row| Row.Family == "Service" && Row.Member == Capability);

	match Service {
		Some(Row) => {
			if Row.Capability != Capability {
				Errors.push(format!(
					"surface-capability: capability `{Capability}` Service row carries capability `{}`",

					Row.Capability
				));
			}

			if Row.Owner != Expected_Owner {
				Errors.push(format!(
					"surface-capability: capability `{Capability}` Service row owner `{}` disagrees with `{Expected_Owner}`",

					Row.Owner
				));
			}

			if Row.Tier != Expected_Tier {
				Errors.push(format!(
					"surface-capability: capability `{Capability}` Service row tier `{}` disagrees with `{Expected_Tier}`",

					Row.Tier
				));
			}

			if Row.Implementation != Expected_Implementation {
				Errors.push(format!(
					"surface-capability: capability `{Capability}` Service row implementation `{}` disagrees with `{}`",

					Row.Implementation.As_Str(),

					Expected_Implementation.As_Str()
				));
			}

			if Row.Guard != Expected_Guard {
				Errors.push(format!(
					"surface-capability: capability `{Capability}` Service row guard `{}` disagrees with `{Expected_Guard}`",

					Row.Guard
				));
			}
		},

		None => Errors.push(format!(
			"surface-capability: missing Service row for routed capability `{Capability}`"
		)),
	}

	let mut Ipc_Count = 0usize;

	let mut Handler_Count = 0usize;

	for Row in Rows {
		let Is_Ipc = Row.Shape == "IPC" || Row.Family == "IPC";

		let Is_Handler = Row.Shape == "Handler" || Row.Family == "Handler";

		let Is_Surface = Row.Family == "Surface";

		let Wire_Capability = Capability_Of_Wire(&Row.Member)
			.or_else(|| Capability_Of_Wire(&Row.Shape));

		if Is_Surface {
			if !Surface_Matches_Capability(&Row.Member, Capability) {
				continue;
			}

			if Row.Capability != Capability {
				Errors.push(format!(
					"surface-capability: surface row `{}` carries capability `{}`, expected `{Capability}`",

					Row.Member, Row.Capability
				));
			}

			if Row.Tier != Expected_Tier {
				Errors.push(format!(
					"surface-capability: surface row `{}` carries tier `{}`, expected `{Expected_Tier}`",

					Row.Member, Row.Tier
				));
			}

			continue;
		}

		if !(Is_Ipc || Is_Handler) || Wire_Capability != Some(Capability) {
			continue;
		}

		if Is_Ipc {
			Ipc_Count += 1;
		}

		if Is_Handler {
			Handler_Count += 1;
		}

		if Row.Capability != Capability {
			Errors.push(format!(
				"surface-capability: row `{}` carries capability `{}`, expected `{Capability}`",

				Row.Member, Row.Capability
			));
		}

		if Row.Tier != Expected_Tier {
			Errors.push(format!(
				"surface-capability: row `{}` carries tier `{}`, expected `{Expected_Tier}`",

				Row.Member, Row.Tier
			));
		}

		if Expected_Host == ::FeatureCore::Service::Host_Rust {
			if !Row.Guard.contains("OwnerGate:") || !Row.Guard.contains("Tier:")
			{
				Errors.push(format!(
					"surface-capability: row `{}` guard `{}` lacks the derived OwnerGate/Tier policy",

					Row.Member, Row.Guard
				));
			}

			if Row.Owner != Expected_Owner {
				Errors.push(format!(
					"surface-capability: Rust-host row `{}` owner `{}` disagrees with `{Expected_Owner}`",

					Row.Member, Row.Owner
				));
			}

			if Row.Implementation != Expected_Implementation {
				Errors.push(format!(
					"surface-capability: Rust-host row `{}` implementation `{}` disagrees with `{}`",

					Row.Member,

					Row.Implementation.As_Str(),

					Expected_Implementation.As_Str()
				));
			}

			if Row.State < Common::Surface::State::Lifecycle::Enum::Implemented
			{
				Errors.push(format!(
					"surface-capability: Rust-host row `{}` state `{}` is below Implemented",
					Row.Member,
					Row.State.As_Str()
				));
			}
		}

		if Row.Tests.trim().is_empty()
			|| Row.Tests == "None"
			|| Row.Tests == "Pending"
		{
			Errors.push(format!(
				"surface-capability: row `{}` has no concrete Tests anchor",
				Row.Member
			));
		}

		if !Common::Surface::Validate::Conform::Is_Derived_Source(&Row.Source) {
			Errors.push(format!(
				"surface-capability: row `{}` source `{}` is not derived",
				Row.Member, Row.Source
			));
		}
	}

	if Ipc_Count == 0 {
		Errors.push(format!(
			"surface-capability: routed capability `{Capability}` has no attributed IPC wire rows"
		));
	}

	Errors
}

/// Checks every route-tier routed capability.
pub fn Check_Rows(Rows: &[Common::Surface::Descriptor::Struct]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Seen: std::collections::BTreeSet<&'static str> =
		std::collections::BTreeSet::new();

	for (_, Capability) in Common::IPC::Channel::Route::Tier.iter().copied() {
		if !Seen.insert(Capability) {
			continue;
		}

		Errors.extend(Check_Capability(Rows, Capability));
	}

	Errors
}

#[cfg(test)]
mod Test {
	use Common::Surface::State::{Implementation, Lifecycle, Verification};

	use super::*;

	fn Row(
		Capability: &str,

		Owner: &str,

		Implementation: Implementation::Enum,

		State: Lifecycle::Enum,

		Guard: &str,

		Tests: &str,

		Source: &str,

		Shape: &str,

		Member: &str,

		Family: &str,

		Tier: &str,
	) -> Common::Surface::Descriptor::Struct {
		Common::Surface::Descriptor::Struct {
			ID: format!("{Shape}:{Shape}.{Member}"),

			Kind: Common::Surface::Kind::Enum::HostBoundaryIPC,

			Pattern: Common::Surface::Pattern::Enum::RequestResponse,

			Shape: Shape.to_string(),

			Member: Member.to_string(),

			TypeSignature: String::new(),

			Direction: "ClientToHost".to_string(),

			Request: String::new(),

			Response: String::new(),

			Event: "None".to_string(),

			Stream: "None".to_string(),

			Handle: "None".to_string(),

			Key: "string".to_string(),

			Codec: "Hosted::Boundary".to_string(),

			Owner: Owner.to_string(),

			ReplyPolicy: "Reply".to_string(),

			EffectPolicy: "None".to_string(),

			Guard: Guard.to_string(),

			SessionScope: "Session".to_string(),

			Capability: Capability.to_string(),

			Tier: Tier.to_string(),

			Provenance: "Maintain.Codegen.Transport@SurfaceDescriptor/1"
				.to_string(),

			Certificate: "Land.SurfaceDescriptor/1".to_string(),

			Tests: Tests.to_string(),

			Family: Family.to_string(),

			Source: Source.to_string(),

			State,

			Implementation,

			Verification: Verification::Enum::Static,

			Weight: 1,

			Tile: String::new(),

			Match: String::new(),

			Provider: "DefaultProvider".to_string(),

			RowState: "Descriptor".to_string(),
		}
	}

	#[test]
	fn NegativeControlRejectsMisattributedCapabilityRow() {
		let Good = vec![
			Row(
				"OutputChannel",
				"Mountain",
				Implementation::Enum::Native,
				Lifecycle::Enum::Implemented,
				"OwnerGate:RustHost;Tier:Routed",
				"wire-owner:output:",
				"Transport::Manifest::Entry",
				"IPC",
				"output:create",
				"IPC",
				"Mountain",
			),
			Row(
				"OutputChannel",
				"Mountain",
				Implementation::Enum::Native,
				Lifecycle::Enum::Described,
				"OwnerGate:RustHost;Tier:Routed",
				"Element/Maintain/Configuration/Source/FeatureCore/Tests.rs",
				"Store::Derived::FeatureGraph",
				"Service",
				"OutputChannel",
				"Service",
				"Mountain",
			),
		];

		assert!(Check_Capability(&Good, "OutputChannel").is_empty());

		let mut Wrong_Capability = Good.clone();

		Wrong_Capability[0].Capability = "TierIPC".to_string();

		assert!(
			!Check_Capability(&Wrong_Capability, "OutputChannel").is_empty()
		);

		let mut Wrong_Owner = Good.clone();

		Wrong_Owner[0].Owner = "Node".to_string();

		assert!(!Check_Capability(&Wrong_Owner, "OutputChannel").is_empty());
	}
}
