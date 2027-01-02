//! # FeatureCore::ProfileSurfaces: profile-parameterized Surface policy and variant coverage matrix
//!
//! ## Contract
//!
//! - `Capability_Name(Row, Capabilities) -> Option<&'static str>`: maps one
//!   canonical `Common::Surface::Descriptor::Struct` body row (carried by the
//!   `Common::Notice::SurfaceDescriptor` Container row) to the FeatureCore
//!   capability that parameterizes it: the row's `Capability` label without the
//!   `Tier` prefix when it names a registry capability, else the row's `Family`
//!   or `Shape` when it names a capability; `None` means the row is
//!   profile-independent (stock-renderer `MainThreadProtocol` rows, local-only
//!   UI surfaces, provider/object/context-key families and other rows whose
//!   behavior does not vary by build profile).
//! - `Matrix(Root) -> Result<Matrix, String>` resolves every generated profile
//!   through `FeatureCore::Resolve::All`; `Matrix_Of(Core, Root)` resolves the
//!   same matrix from an already derived `::FeatureCore::Model::Core` (used by
//!   the `Maintain.FeatureCore` derivation so its artifacts and certificate
//!   come from the same core rows without re-resolving profiles). Both read
//!   `Build::Resolution::Profile_Descriptor::All`, derive the canonical
//!   SurfaceDescriptor Container rows through `DeriveTransport::Transport::Fn`
//!   + `Project::SurfaceDescriptor::Derive::Fn`, projects their body rows
//!     through the
//!   shared `Common::Surface::Project::Rows` selector (canonical order,
//!   validated), aggregates closure progress with
//!   `Common::Surface::Report::Struct::Of`, validates conformance with
//!   `Common::Surface::Validate::Conform::Rows`, and computes:
//!   - one `ProfileRow` per generated profile: identity (base/reactor/preset/
//!     shell/workbench/extension host/transport/variant/flavor), every
//!     capability's resolved value plus effective host/owner
//!     (`ServicePlan::Host_For_Value`/`Owner_For_Value`), surface totals,
//!     owner-resolved/owner-overridden/profile-independent counts, explicit
//!     disabled surfaces, lost surfaces, missing-or-stub rows,
//!     enabled/reachable features and conformance hook count;
//!   - one `VariantRow` per `(Variant, Shell, Workbench, Preset)` group of
//!     generated descriptors with profile count, covered surface kinds and
//!     aggregate verdict (covers Mountain Full/RustOnly/NodeFirst/Embedded/
//!     Minimal and the Node/Browser server packages without naming them in a
//!     hand-maintained table);
//!   - one `InvariantRow` per coverage rule and the collected findings.
//! - Invariants: `profile-descriptor-parity` (resolved profiles and generated
//!   descriptors agree 1:1), `capability-values-valid` (every resolved value is
//!   an allowed capability value), `no-implicit-disabled` (`Disabled` only for
//!   capabilities that declare `Disabled` among their allowed values),
//!   `no-functionality-loss` (every canonical row is classified and every
//!   profile keeps every row: no row is dropped, no row resolves to a disabled
//!   owner unless the capability is explicitly disabled by its registry policy
//!   or the row is an explicit `Implementation::Disabled` decision, and no row
//!   is Stub/Missing), `variant-coverage` (every variant/shell/workbench/preset
//!   group has at least one profile and every profile enables at least one
//!   feature), `closure-conformance` (the shared Surface validation accepts
//!   every canonical row).
//! - `Validate(Matrix)`: returns one joined message listing every finding.
//! - `Summary(Matrix)`: portable one-line report for the gate check and
//!   reports.
//!
//! ## Limits
//!
//! - Pure derivation over existing owners; writes no artifact and carries no
//!   profile, feature or capability list of its own.
//! - Per-(profile, row) policy is computed as compact aggregates plus
//!   capability resolutions; it is not materialized as a second descriptor
//!   table and does not duplicate rows per profile.
//! - Profile-parameterized descriptor columns in the canonical row set remain
//!   owned by `DeriveTransport::Transport::Project::SurfaceDescriptor`
//!   (task-29); this module consumes the canonical rows and resolves their
//!   capability/owner policy per profile.

/// One capability's resolved value and effective host/owner in one profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityResolution {
	/// FeatureCore capability name (without the `Tier` prefix).
	pub Name: String,

	/// Resolved tier value in this profile.
	pub Value: String,

	/// Effective service host class from `ServicePlan::Host_For_Value`.
	pub Host: &'static str,

	/// Effective owner plane from `ServicePlan::Owner_For_Value`.
	pub Owner: &'static str,

	/// Whether the resolved value is one of the capability's allowed values.
	pub Valid: bool,

	/// Whether the resolved `Disabled` value is an allowed registry policy
	/// (`Disabled` is one of the capability's declared values).
	pub ExplicitDisabled: bool,
}

/// One generated profile's resolved surface coverage and owner policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileRow {
	pub Profile: String,

	pub Base: String,

	pub Reactor: bool,

	pub Preset: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Variant: String,

	pub Flavor: String,

	pub Capabilities: Vec<CapabilityResolution>,

	pub SurfaceTotal: usize,

	pub OwnerResolved: usize,

	pub OwnerOverridden: usize,

	pub ProfileIndependent: usize,

	pub DisabledSurfaces: usize,

	pub LostSurfaces: usize,

	pub MissingOrStub: usize,

	pub EnabledFeatures: usize,

	pub ReachableFeatures: usize,

	pub ConformanceHooks: usize,

	pub Ok: bool,
}

/// One variant/shell/workbench/preset group of generated profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantRow {
	pub Variant: String,

	pub Shell: String,

	pub Workbench: String,

	pub Preset: String,

	pub Profiles: usize,

	pub SurfaceKinds: Vec<String>,

	pub Ok: bool,
}

/// The derived profile-parameterized surface matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
	pub Profiles: Vec<ProfileRow>,

	pub Variants: Vec<VariantRow>,

	pub Rows: usize,

	pub CapabilityLinked: usize,

	pub ProfileIndependent: usize,

	pub SupportScore: f64,

	pub ClosureClosed: usize,

	pub ClosureDisabled: usize,

	pub ClosureGaps: usize,

	pub Invariants: Vec<InvariantRow>,

	pub Findings: Vec<String>,
}

/// Maps one canonical descriptor row to the capability name that parameterizes
/// it, or `None` when the row is profile-independent.
pub fn Match_Capability<'a>(
	Row: &Common::Surface::Descriptor::Struct,

	Names: &[&'a str],
) -> Option<&'a str> {
	let Find =
		|Candidate: &str| Names.iter().copied().find(|Each| *Each == Candidate);

	let Trimmed =
		Row.Capability.strip_prefix("Tier").unwrap_or(&Row.Capability);

	if let Some(Name) = Find(Trimmed) {
		return Some(Name);
	}

	if let Some(Name) = Find(&Row.Capability) {
		return Some(Name);
	}

	if let Some(Name) = Find(&Row.Family) {
		return Some(Name);
	}

	Find(&Row.Shape)
}

/// Maps one canonical descriptor row to the FeatureCore capability that
/// parameterizes it, or `None` when the row is profile-independent.
pub fn Capability_Name<'a>(
	Row: &Common::Surface::Descriptor::Struct,

	Capabilities: &'a [CapabilityRow],
) -> Option<&'a str> {
	let Names: Vec<&'a str> =
		Capabilities.iter().map(|Each| Each.Name).collect();

	Match_Capability(Row, &Names)
}

/// One profile's lookup in a derived matrix.
pub fn Profile<'a>(Matrix: &'a Matrix, Name: &str) -> Option<&'a ProfileRow> {
	Matrix.Profiles.iter().find(|Each| Each.Profile == Name)
}

/// Derives the profile-parameterized surface policy and variant coverage matrix
/// from the resolved profiles of the registry.
///
/// # Errors
///
/// Returns a message when the transport model or canonical SurfaceDescriptor
/// rows cannot be derived or validated.
pub fn Matrix(Root: &Path) -> Result<Matrix, String> {
	let Snapshots: Vec<FeatureSnapshot> = super::Resolve::All(Root)?;

	let Capabilities: Vec<CapabilityDef> = Registry::Capability::Capabilities::Fn()
		.iter()
		.map(::FeatureCore::Model::Capability_Def)
		.collect();

	Build_Matrix(&Snapshots, &Capabilities, Root)
}

/// Derives the profile-parameterized surface policy and variant coverage matrix
/// from an already derived `FeatureCore::Model::Core`.
///
/// # Errors
///
/// Returns a message when the transport model or canonical SurfaceDescriptor
/// rows cannot be derived or validated.
pub fn Matrix_Of(
	Core: &::FeatureCore::Model::Core,

	Root: &Path,
) -> Result<Matrix, String> {
	Build_Matrix(&Core.Profiles, &Core.Capabilities, Root)
}

fn Build_Matrix(
	Snapshots: &[FeatureSnapshot],

	Capabilities: &[CapabilityDef],

	Root: &Path,
) -> Result<Matrix, String> {
	let Descriptors = crate::Build::Resolution::Profile_Descriptor::All();

	let Model = ::DeriveTransport::Transport::Fn::Fn(Root)
		.map_err(|Why| format!("profile-surfaces: transport model: {Why:?}"))?;

	let Rows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, Root,
		)
		.map_err(|Why| {
			format!("profile-surfaces: surface descriptor rows: {Why}")
		})?;

	let Descriptor_Rows: Vec<Common::Surface::Descriptor::Struct> =
		Rows.into_iter().map(|Row| Row.Body).collect();

	let Selector = Common::Surface::Project::Selector {
		Include_Disabled: true,

		..Common::Surface::Project::Selector::default()
	};

	let Projected = Common::Surface::Project::Rows(&Descriptor_Rows, &Selector)
		.map_err(|Why| format!("profile-surfaces: canonical rows: {Why}"))?;

	let Report = Common::Surface::Report::SurfaceReportRow::Of(&Projected);

	let Closure_Check = Common::Surface::Validate::Conform::Rows(&Projected);

	let Capability_Names: Vec<&str> =
		Capabilities.iter().map(|Each| Each.Name.as_str()).collect();

	let Row_Capabilities: Vec<Option<&str>> = Projected
		.iter()
		.map(|Row| Match_Capability(Row, &Capability_Names))
		.collect();

	let Capability_Linked =
		Row_Capabilities.iter().filter(|Each| Each.is_some()).count();

	let Profile_Independent = Projected.len().saturating_sub(Capability_Linked);

	let Surface_Kinds: Vec<String> = {
		let mut Kinds: BTreeSet<String> = BTreeSet::new();

		for Row in &Projected {
			Kinds.insert(Row.Kind.As_Str().to_string());
		}

		Kinds.into_iter().collect()
	};

	let mut Profile_Rows: Vec<ProfileRow> = Vec::with_capacity(Snapshots.len());

	let mut Variants: BTreeMap<
		(String, String, String, String),
		(usize, bool),
	> = BTreeMap::new();

	let mut Findings: Vec<String> = Vec::new();

	let mut Invalid_Capabilities: usize = 0;

	let mut Implicit_Disabled: usize = 0;

	let mut Lost_Total: usize = 0;

	let mut Missing_Total: usize = 0;

	let mut Unclassified: usize = 0;

	for Snapshot in Snapshots {
		let Descriptor = crate::Build::Resolution::Profile_Descriptor::Find(
			&Snapshot.Profile,
		);

		let (Preset, Variant, Flavor) = match Descriptor {
			Some(Each) => {
				(
					Each.Preset.to_string(),
					Each.Variant.to_string(),
					Each.Flavor.to_string(),
				)
			},

			None => (String::new(), String::new(), Snapshot.Flavor.clone()),
		};

		let mut Resolutions: Vec<CapabilityResolution> =
			Vec::with_capacity(Capabilities.len());

		for Capability in Capabilities {
			let Value = Snapshot
				.Capabilities
				.get(Capability.Name.as_str())
				.cloned()
				.unwrap_or_else(|| Capability.Default.clone());

			let Valid = Capability.Values.iter().any(|Each| *Each == Value);

			let (Host, Owner) = match super::RoutePolicy::Host_Owner(
				&Snapshot.Shell,
				&Snapshot.Workbench,
				&Snapshot.ExtensionHost,
				&Snapshot.Transport,
				&Capability.Name,
				&Value,
			) {
				Ok(Pair) => Pair,

				Err(Why) => {
					Findings.push(format!(
						"profile {}: capability {}: {Why}",
						Snapshot.Profile, Capability.Name
					));

					let Host = ServicePlan::Host_For_Value(
						&Value,
						Capability.Strategy,
					);

					(
						Host,
						ServicePlan::Owner_For_Value(
							&Capability.Domain,
							&Value,
							Host,
						),
					)
				},
			};

			let Explicit_Disabled = Value == "Disabled"
				&& Capability.Values.iter().any(|Each| *Each == "Disabled");

			if !Valid {
				Invalid_Capabilities += 1;

				Findings.push(format!(
					"profile {}: capability {} resolved invalid value {Value}",
					Snapshot.Profile, Capability.Name
				));
			}

			if Value == "Disabled" && !Explicit_Disabled {
				Implicit_Disabled += 1;

				Findings.push(format!(
					"profile {}: capability {} resolves Disabled but its declared values do not allow Disabled (default {})",

					Snapshot.Profile, Capability.Name, Capability.Default
				));
			}

			Resolutions.push(CapabilityResolution {
				Name: Capability.Name.clone(),

				Value,

				Host,

				Owner,

				Valid,

				ExplicitDisabled: Explicit_Disabled,
			});
		}

		let mut Owner_Resolved: usize = 0;

		let mut Owner_Overridden: usize = 0;

		let mut Disabled_Surfaces: usize = 0;

		let mut Lost_Surfaces: usize = 0;

		let mut Missing: usize = 0;

		for (Index, Row) in Projected.iter().enumerate() {
			let Resolution = Row_Capabilities[Index].and_then(|Name| {
				Resolutions.iter().find(|Each| Each.Name == Name)
			});

			if Row_Capabilities[Index].is_some() && Resolution.is_none() {
				Unclassified += 1;

				Findings.push(format!(
					"profile {}: surface row {} names a capability with no resolution",
					Snapshot.Profile, Row.ID
				));
			}

			let Explicit_Disabled = Row.Implementation.Is_Disabled()
				|| Resolution
					.map(|Each| Each.Owner == "None" && Each.ExplicitDisabled)
					.unwrap_or(false);

			if Explicit_Disabled {
				Disabled_Surfaces += 1;
			}

			if Row.Implementation.Is_Missing_Or_Stub() {
				Missing += 1;
			}

			if let Some(Each) = Resolution {
				Owner_Resolved += 1;

				if Each.Owner != Row.Owner {
					Owner_Overridden += 1;
				}

				if Each.Owner == "None"
					&& !Each.ExplicitDisabled
					&& !Row.Implementation.Is_Disabled()
				{
					Lost_Surfaces += 1;

					Findings.push(format!(
						"profile {}: surface row {} loses its owner (capability {} resolved {})",
						Snapshot.Profile, Row.ID, Each.Name, Each.Value
					));
				}
			} else if !Row.Implementation.Is_Disabled() && Row.Owner == "None" {
				Lost_Surfaces += 1;

				Findings.push(format!(
					"profile {}: surface row {} has no owner",
					Snapshot.Profile, Row.ID
				));
			}
		}

		Lost_Total += Lost_Surfaces;

		Missing_Total += Missing;

		let Enabled_Features =
			Snapshot.Features.iter().filter(|Each| Each.Enabled).count();

		let Reachable_Features =
			Snapshot.Features.iter().filter(|Each| Each.Reachable).count();

		let Ok_Value = Resolutions.iter().all(|Each| Each.Valid)
			&& Lost_Surfaces == 0
			&& Missing == 0
			&& Enabled_Features > 0;

		if Enabled_Features == 0 {
			Findings.push(format!(
				"profile {}: enables no FeatureCore feature",
				Snapshot.Profile
			));
		}

		let Group_Key = (
			Variant.clone(),
			Snapshot.Shell.clone(),
			Snapshot.Workbench.clone(),
			Preset.clone(),
		);

		let Entry = Variants.entry(Group_Key).or_insert((0, true));

		Entry.0 += 1;

		Entry.1 = Entry.1 && Ok_Value;

		Profile_Rows.push(ProfileRow {
			Profile: Snapshot.Profile.clone(),

			Base: Snapshot.Base.clone(),

			Reactor: Snapshot.Reactor,

			Preset,

			Shell: Snapshot.Shell.clone(),

			Workbench: Snapshot.Workbench.clone(),

			ExtensionHost: Snapshot.ExtensionHost.clone(),

			Transport: Snapshot.Transport.clone(),

			Variant,

			Flavor,

			Capabilities: Resolutions,

			SurfaceTotal: Projected.len(),

			OwnerResolved: Owner_Resolved,

			OwnerOverridden: Owner_Overridden,

			ProfileIndependent: Projected.len().saturating_sub(Owner_Resolved),

			DisabledSurfaces: Disabled_Surfaces,

			LostSurfaces: Lost_Surfaces,

			MissingOrStub: Missing,

			EnabledFeatures: Enabled_Features,

			ReachableFeatures: Reachable_Features,

			ConformanceHooks: Snapshot.Conformance.len(),

			Ok: Ok_Value,
		});
	}

	let Claims: Vec<super::RoutePolicy::Claim> = Profile_Rows
		.iter()
		.map(|Row| {
			super::RoutePolicy::Claim {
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

	let Route_Problems = super::RoutePolicy::Claim_Problems(&Claims);

	Findings.extend(Route_Problems.iter().cloned());

	let Variant_Rows: Vec<VariantRow> = Variants
		.into_iter()
		.map(|((Variant, Shell, Workbench, Preset), (Profiles, Ok_Value))| {
			VariantRow {
				Variant,

				Shell,

				Workbench,

				Preset,

				Profiles,

				SurfaceKinds: Surface_Kinds.clone(),

				Ok: Ok_Value,
			}
		})
		.collect();

	// ---- invariants ----

	let Resolved_Names: BTreeSet<&str> =
		Snapshots.iter().map(|Each| Each.Profile.as_str()).collect();

	let Descriptor_Names: BTreeSet<&str> =
		Descriptors.iter().map(|Each| Each.Name).collect();

	let Parity = Resolved_Names == Descriptor_Names;

	if !Parity {
		for Name in Resolved_Names.symmetric_difference(&Descriptor_Names) {
			Findings.push(format!(
				"profile-descriptor-parity: {} exists on only one side (resolved profiles vs generated Profile_Descriptors.rs)",

				Name
			));
		}
	}

	let Invariants = vec![
		Invariant(
			"profile-descriptor-parity",
			Parity,
			format!(
				"resolved profiles={} generated descriptors={}",
				Resolved_Names.len(),
				Descriptor_Names.len()
			),
		),
		Invariant(
			"capability-values-valid",
			Invalid_Capabilities == 0,
			format!(
				"{} invalid capability resolutions across {} profiles",
				Invalid_Capabilities,
				Profile_Rows.len()
			),
		),
		Invariant(
			"no-implicit-disabled",
			Implicit_Disabled == 0,
			format!(
				"{} implicit disabled capability resolutions (only a declared Disabled value is explicit)",
				Implicit_Disabled
			),
		),
		Invariant(
			"no-functionality-loss",
			Lost_Total == 0
				&& Missing_Total == 0
				&& Unclassified == 0
				&& Capability_Linked + Profile_Independent == Projected.len(),
			format!(
				"rows={} capability_linked={} profile_independent={} lost={} missing_or_stub={} unclassified={}",
				Projected.len(),
				Capability_Linked,
				Profile_Independent,
				Lost_Total,
				Missing_Total,
				Unclassified
			),
		),
		Invariant(
			"variant-coverage",
			!Variant_Rows.is_empty()
				&& Variant_Rows.iter().all(|Each| Each.Ok)
				&& Variant_Rows.iter().map(|Each| Each.Profiles).sum::<usize>()
					== Descriptors.len()
				&& Profile_Rows.iter().all(|Each| Each.EnabledFeatures > 0),
			format!(
				"variant_groups={} profiles={} descriptors={}",
				Variant_Rows.len(),
				Variant_Rows.iter().map(|Each| Each.Profiles).sum::<usize>(),
				Descriptors.len()
			),
		),
		Invariant(
			"closure-conformance",
			Closure_Check.is_ok(),
			match &Closure_Check {
				Ok(()) => format!("{} canonical rows conform", Projected.len()),

				Err(Why) => Why.clone(),
			},
		),
		Invariant(
			"capability-route-truth",
			Route_Problems.is_empty(),
			format!(
				"{} profiles compared against route dimensions; {} route/capability findings",
				Profile_Rows.len(),
				Route_Problems.len()
			),
		),
	];

	let mut Findings_Final: Vec<String> = Findings;

	for Row in &Invariants {
		if !Row.Ok
			&& !Findings_Final
				.iter()
				.any(|Each| Each.starts_with(&format!("{}:", Row.ID)))
		{
			Findings_Final.push(format!("{}: {}", Row.ID, Row.Detail));
		}
	}

	Ok(Matrix {
		Profiles: Profile_Rows,

		Variants: Variant_Rows,

		Rows: Projected.len(),

		CapabilityLinked: Capability_Linked,

		ProfileIndependent: Profile_Independent,

		SupportScore: Report.Support_Score,

		ClosureClosed: Report.Closed,

		ClosureDisabled: Report.Disabled,

		ClosureGaps: Report.Gaps,

		Invariants,

		Findings: Findings_Final,
	})
}

/// Validates the derived matrix; returns one joined message listing every
/// finding.
///
/// # Errors
///
/// Returns the joined findings when any invariant failed.
pub fn Validate(Matrix: &Matrix) -> Result<(), String> {
	if Matrix.Findings.is_empty() {
		Ok(())
	} else {
		Err(Matrix.Findings.join("; "))
	}
}

/// One-line human summary of the profile-parameterized surface matrix.
pub fn Summary(Matrix: &Matrix) -> String {
	let Failed = Matrix.Invariants.iter().filter(|Each| !Each.Ok).count();

	format!(
		"profile-surfaces profiles={} variants={} rows={} capability_linked={} profile_independent={} support={:.2} closure={}/{} invariants_ok={}/{}",
		Matrix.Profiles.len(),
		Matrix.Variants.len(),
		Matrix.Rows,
		Matrix.CapabilityLinked,
		Matrix.ProfileIndependent,
		Matrix.SupportScore,
		Matrix.ClosureClosed,
		Matrix.Rows,
		Matrix.Invariants.len().saturating_sub(Failed),
		Matrix.Invariants.len()
	)
}

/// Renders the compact typed Rust projection of the profile-parameterized
/// surface matrix (one row per generated profile and one per variant group).
/// Pure text: emission is owned by the FeatureCore derivation when wired.
pub fn Render_Rust(Matrix: &Matrix) -> String {
	let mut Out = String::from(
		"// Profile-parameterized Surface policy matrix (FeatureCore::ProfileSurfaces).\n\n",
	);

	let _ = writeln!(
		Out,
		"/// Number of generated profiles in the matrix.\npub const PROFILE_COUNT:usize = {}usize;\n",
		Matrix.Profiles.len()
	);

	let _ = writeln!(
		Out,
		"/// Number of variant/shell/workbench/preset groups.\npub const VARIANT_COUNT:usize = {}usize;\n",
		Matrix.Variants.len()
	);

	Out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct ProfileSurfaceRow {\n\tpub Profile:&'static str,\n\tpub Base:&'static str,\n\tpub Reactor:bool,\n\tpub Preset:&'static str,\n\tpub Shell:&'static str,\n\tpub Workbench:&'static str,\n\tpub ExtensionHost:&'static str,\n\tpub Transport:&'static str,\n\tpub Variant:&'static str,\n\tpub Flavor:&'static str,\n\tpub Capabilities:&'static str,\n\tpub SurfaceTotal:usize,\n\tpub OwnerResolved:usize,\n\tpub OwnerOverridden:usize,\n\tpub ProfileIndependent:usize,\n\tpub DisabledSurfaces:usize,\n\tpub LostSurfaces:usize,\n\tpub MissingOrStub:usize,\n\tpub EnabledFeatures:usize,\n\tpub ReachableFeatures:usize,\n\tpub ConformanceHooks:usize,\n\tpub Ok:bool,\n}\n\n");

	Out.push_str("pub const PROFILES:&[ProfileSurfaceRow] = &[\n");

	for Row in &Matrix.Profiles {
		let Capabilities = Row
			.Capabilities
			.iter()
			.map(|Each| format!("{}={}", Each.Name, Each.Value))
			.collect::<Vec<String>>()
			.join(",");

		let _ = writeln!(
			Out,
			"\tProfileSurfaceRow {{ Profile: {:?}, Base: {:?}, Reactor: {}, Preset: {:?}, Shell: {:?}, Workbench: {:?}, ExtensionHost: {:?}, Transport: {:?}, Variant: {:?}, Flavor: {:?}, Capabilities: {:?}, SurfaceTotal: {}, OwnerResolved: {}, OwnerOverridden: {}, ProfileIndependent: {}, DisabledSurfaces: {}, LostSurfaces: {}, MissingOrStub: {}, EnabledFeatures: {}, ReachableFeatures: {}, ConformanceHooks: {}, Ok: {} }},",
			Row.Profile,
			Row.Base,
			Row.Reactor,
			Row.Preset,
			Row.Shell,
			Row.Workbench,
			Row.ExtensionHost,
			Row.Transport,
			Row.Variant,
			Row.Flavor,
			Capabilities,
			Row.SurfaceTotal,
			Row.OwnerResolved,
			Row.OwnerOverridden,
			Row.ProfileIndependent,
			Row.DisabledSurfaces,
			Row.LostSurfaces,
			Row.MissingOrStub,
			Row.EnabledFeatures,
			Row.ReachableFeatures,
			Row.ConformanceHooks,
			Row.Ok
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct VariantSurfaceRow {\n\tpub Variant:&'static str,\n\tpub Shell:&'static str,\n\tpub Workbench:&'static str,\n\tpub Preset:&'static str,\n\tpub Profiles:usize,\n\tpub Ok:bool,\n}\n\n");

	Out.push_str("pub const VARIANTS:&[VariantSurfaceRow] = &[\n");

	for Row in &Matrix.Variants {
		let _ = writeln!(
			Out,
			"\tVariantSurfaceRow {{ Variant: {:?}, Shell: {:?}, Workbench: {:?}, Preset: {:?}, Profiles: {}, Ok: {} }},",
			Row.Variant,
			Row.Shell,
			Row.Workbench,
			Row.Preset,
			Row.Profiles,
			Row.Ok
		);
	}

	Out.push_str("];\n");

	Out
}

/// Renders the compact TypeScript projection of the profile-parameterized
/// surface matrix for consumers that read the profile coverage at runtime.
pub fn Render_TS(Matrix: &Matrix) -> String {
	let mut Out = String::from(
		"// Profile-parameterized Surface policy matrix (FeatureCore::ProfileSurfaces).\n\n",
	);

	Out.push_str("export interface ProfileSurfaceRow {\n\treadonly Profile: string;\n\treadonly Base: string;\n\treadonly Reactor: boolean;\n\treadonly Preset: string;\n\treadonly Shell: string;\n\treadonly Workbench: string;\n\treadonly ExtensionHost: string;\n\treadonly Transport: string;\n\treadonly Variant: string;\n\treadonly Flavor: string;\n\treadonly Capabilities: string;\n\treadonly SurfaceTotal: number;\n\treadonly OwnerResolved: number;\n\treadonly OwnerOverridden: number;\n\treadonly ProfileIndependent: number;\n\treadonly DisabledSurfaces: number;\n\treadonly LostSurfaces: number;\n\treadonly MissingOrStub: number;\n\treadonly EnabledFeatures: number;\n\treadonly ReachableFeatures: number;\n\treadonly ConformanceHooks: number;\n\treadonly Ok: boolean;\n}\n\n");

	Out.push_str(
		"export const ProfileSurfaceRows: readonly ProfileSurfaceRow[] = [\n",
	);

	for Row in &Matrix.Profiles {
		let Capabilities = Row
			.Capabilities
			.iter()
			.map(|Each| format!("{}={}", Each.Name, Each.Value))
			.collect::<Vec<String>>()
			.join(",");

		let _ = writeln!(
			Out,
			"\t{{ Profile: {:?}, Base: {:?}, Reactor: {}, Preset: {:?}, Shell: {:?}, Workbench: {:?}, ExtensionHost: {:?}, Transport: {:?}, Variant: {:?}, Flavor: {:?}, Capabilities: {:?}, SurfaceTotal: {}, OwnerResolved: {}, OwnerOverridden: {}, ProfileIndependent: {}, DisabledSurfaces: {}, LostSurfaces: {}, MissingOrStub: {}, EnabledFeatures: {}, ReachableFeatures: {}, ConformanceHooks: {}, Ok: {} }},",
			Row.Profile,
			Row.Base,
			Row.Reactor,
			Row.Preset,
			Row.Shell,
			Row.Workbench,
			Row.ExtensionHost,
			Row.Transport,
			Row.Variant,
			Row.Flavor,
			Capabilities,
			Row.SurfaceTotal,
			Row.OwnerResolved,
			Row.OwnerOverridden,
			Row.ProfileIndependent,
			Row.DisabledSurfaces,
			Row.LostSurfaces,
			Row.MissingOrStub,
			Row.EnabledFeatures,
			Row.ReachableFeatures,
			Row.ConformanceHooks,
			Row.Ok
		);
	}

	Out.push_str("];\n\n");

	let _ = writeln!(
		Out,
		"export const ProfileSurfaceCount = {};\nexport const VariantSurfaceCount = {};",
		Matrix.Profiles.len(),
		Matrix.Variants.len()
	);

	Out
}

fn Invariant(ID: &str, Passed: bool, Detail: String) -> InvariantRow {
	InvariantRow { ID: ID.to_string(), Ok: Passed, Detail }
}

#[cfg(test)]
#[path = "ProfileSurfaces/Test.rs"]
mod Test;

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt::Write,
	path::Path,
};

use ::FeatureCore::{
	Model::{CapabilityDef, CapabilityRow, FeatureSnapshot, InvariantRow},
	Registry,
};

use super::ServicePlan;
