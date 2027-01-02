//! # CodegenMainThreadProtocol::MainThreadProtocolInference::InferWithIndex: one public inference leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::InferWithIndex` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Pure inference over an already-built Mountain index. Tests use this.
pub fn Fn(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Policy: &ProtocolPolicy::MainThreadProtocolPolicy,

	Index: &MountainIndex,
) -> Result<Inference, String> {
	let mut Result = Inference::default();

	let (Upstream, _) = crate::MainThreadProtocol::Derive::Collect::Fn(Facts);

	let Wire = &Policy.WireDerivation;

	let WireOverrides = Wire.WireOverrides;

	let LegacyWireRows = Wire.LegacyWireRows;

	let PayloadPolicy = Policy.PayloadShapes;

	let Ambiguous = DeriveAmbiguousNames(&Upstream, Index);

	let SCMSurfaces = DeriveSCMSurfaces(Policy);

	let AllShapeMethods = ShapeMethods(&Upstream);

	let Files = ShapeFiles(&Upstream, Index);

	for (Key, (Shape, Method, Fact)) in &Upstream {
		let Bare = Method.strip_prefix('$').unwrap_or(Method);

		let Default = DefaultWire(Shape, Method, &Ambiguous, &SCMSurfaces);

		let Candidates = WireCandidates(
			Shape,
			Method,
			Index,
			&Files,
			&AllShapeMethods,
			&Ambiguous,
			&SCMSurfaces,
		);

		let Authored = WireOverrides.iter().find(|Row| Row.Key == Key.as_str());

		if let Some(Override) = Authored {
			let WireName = Override.Wire.to_string();

			let Reason = Override.Reason.to_string();

			let Provenance = Override
				.Provenance
				.map(str::to_string)
				.unwrap_or_else(|| ProvenancePath(Key, "WireOverrides"));

			if WireName.is_empty() {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: Wire must be a non-empty string"
				));
			}

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: authored exception needs a Reason"
				));
			}

			if !WireName.is_empty() && !Index.Literals.contains_key(&WireName) {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: stale wire {WireName}; no Mountain customer accepts it"
				));
			}

			if Candidates.len() == 1
				&& Candidates.contains_key(&WireName)
				&& WireName != Default
			{
				Result.WireOrigins.insert(
					Key.clone(),
					WireOrigin::Mountain {
						Evidence: Candidates
							.values()
							.next()
							.map(|Each| Each.iter().cloned().collect())
							.unwrap_or_default(),
					},
				);

				Result.InferredWireCount += 1;
			} else {
				Result.WireOrigins.insert(
					Key.clone(),
					WireOrigin::Authored { Reason, Provenance },
				);

				Result.AuthoredWireCount += 1;

				if !Candidates.is_empty() && !Candidates.contains_key(&WireName)
				{
					Result.Findings.push(format!(
						"WireOverrides.{Key}: authored wire {WireName} is not among inferred Mountain candidates [{}]",

						Candidates.keys().cloned().collect::<Vec<String>>().join(", ")
					));
				}

				Result.Exceptions.push(Exception {
					Key: Key.clone(),
					Kind: "WireOverride".to_string(),
					Value: WireName.clone(),
					Reason: Override.Reason.to_string(),
					Provenance: ProvenancePath(Key, "WireOverrides"),
				});
			}

			Result.WireByKey.insert(Key.clone(), WireName);
		} else if Candidates.len() == 1 {
			let (WireName, Sources) = Candidates.iter().next().unwrap();

			let WireName = WireName.clone();

			if WireName != Default {
				Result.WireOrigins.insert(
					Key.clone(),
					WireOrigin::Mountain {
						Evidence: Sources.iter().cloned().collect(),
					},
				);

				Result.InferredWireCount += 1;
			} else {
				Result.WireOrigins.insert(Key.clone(), WireOrigin::Default);
			}

			Result.WireByKey.insert(Key.clone(), WireName);
		} else {
			Result.WireByKey.insert(Key.clone(), Default.clone());

			Result.WireOrigins.insert(Key.clone(), WireOrigin::Default);
		}
	}

	for Row in WireOverrides.iter() {
		let Key = Row.Key;

		if !Upstream.contains_key(Key) {
			Result.Errors.push(format!(
				"WireOverrides.{Key}: method is not declared in upstream MainThread facts; move it to LegacyWireRows or remove it"
			));
		}
	}

	for Row in LegacyWireRows.iter() {
		let Key = Row.Key;

		if Upstream.contains_key(Key) {
			Result.Errors.push(format!(
				"LegacyWireRows.{Key}: method is now declared upstream; move it to WireOverrides or remove it"
			));
		}

		let WireName = Row.Wire.to_string();

		let Reason = Row.Reason.to_string();

		if WireName.is_empty() {
			Result.Errors.push(format!(
				"LegacyWireRows.{Key}: Wire must be a non-empty string"
			));
		}

		if !WireName.is_empty() && !Index.Literals.contains_key(&WireName) {
			Result.Errors.push(format!(
				"LegacyWireRows.{Key}: stale legacy wire {WireName}; no Mountain customer accepts it"
			));
		}

		if Reason.is_empty() {
			Result.Errors.push(format!(
				"LegacyWireRows.{Key}: legacy exception needs a Reason"
			));
		}

		Result.WireByKey.insert(Key.to_string(), WireName.clone());

		Result.Exceptions.push(Exception {
			Key: Key.to_string(),
			Kind: "LegacyWire".to_string(),
			Value: WireName,
			Reason,
			Provenance: ProvenancePath(Key, "LegacyWireRows"),
		});
	}

	Result.AmbiguousNames = Ambiguous;

	Result.SCMSurfaces = SCMSurfaces;

	for Shape in &Result.SCMSurfaces {
		if !Upstream.values().any(|(Candidate, ..)| Candidate == Shape) {
			Result.Errors.push(format!(
				"SCMSurfaces.{Shape}: stale shape; not in upstream MainThread facts"
			));

			continue;
		}

		if !Upstream.values().any(|(Candidate, Method, _)| {
			Candidate == Shape && Method.starts_with('$')
		}) {
			Result.Errors.push(format!(
				"SCMSurfaces.{Shape}: stale shape; no upstream `$` method is relayed as a $scm:<bare> wire"
			));
		}
	}

	for Name in Wire.AmbiguousNames.iter() {
		let Name = *Name;

		if !Upstream.values().any(|(_, Method, _)| {
			Method.strip_prefix('$').unwrap_or(Method) == Name
		}) {
			Result.Errors.push(format!(
				"AmbiguousNames.{Name}: stale name; no upstream MainThread method has that bare name"
			));
		} else if !Result.AmbiguousNames.contains(Name) {
			Result.Findings.push(format!(
				"AmbiguousNames.{Name}: redundant; no non-overridden method needs shape qualification"
			));
		}
	}

	let mut PayloadByKey: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut PayloadByMethod: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut LegacyPayloadByMethod: BBTreeMap<String, Value> = BBTreeMap::new();

	for Mapping in PayloadPolicy.iter() {
		let Key = Mapping.Method;

		let IsLegacy = Mapping.Legacy;

		let Reason = Mapping.Reason.to_string();

		let Provenance = Mapping
			.Provenance
			.map(str::to_string)
			.unwrap_or_else(|| ProvenancePath(Key, "PayloadShapes"));

		let Kind = match &Mapping.Kind {
			ProtocolPolicy::PayloadKind::Positional => "Positional",

			ProtocolPolicy::PayloadKind::Object(_) => "Object",

			ProtocolPolicy::PayloadKind::ShowTextDocument => "ShowTextDocument",

			ProtocolPolicy::PayloadKind::ChatBuffers(_) => "ChatBuffers",
		};

		if Reason.is_empty() {
			Result
				.Errors
				.push(format!("PayloadShapes.{Key}: exception needs a Reason"));
		}

		if IsLegacy {
			let AliasOf = Mapping.AliasOf.to_string();

			let Some((_, MethodKey, Fact)) = Upstream.get(&AliasOf) else {
				Result.Errors.push(format!(
					"PayloadShapes.{Key}: Legacy payload mapping needs AliasOf naming an upstream key, got {AliasOf}"
				));

				continue;
			};

			let MethodKey = Key.rsplit('/').next().unwrap_or(Key).to_string();

			let Clean =
				CleanPayload(Key, Mapping, &Params(Fact), &mut Result.Errors);

			let DerivedAlias =
				Result.WireByKey.get(&AliasOf).cloned().and_then(|Wire| {
					LegacyRowsWire(LegacyWireRows, &MethodKey)
						.filter(|LegacyWire| LegacyWire == &Wire)
						.map(|_| AliasOf.clone())
				});

			if let Some(Clean) = Clean {
				LegacyPayloadByMethod.insert(MethodKey.clone(), Clean.clone());

				PayloadByMethod.insert(MethodKey.clone(), Clean);

				if DerivedAlias.as_deref() == Some(AliasOf.as_str()) {
					Result.PayloadOrigins.insert(
						Key.to_string(),
						PayloadOrigin::Derived {
							Evidence: format!("wire-alias:{AliasOf}->{Key}"),
						},
					);

					Result
						.LegacyPayloadAliases
						.insert(Key.to_string(), AliasOf.clone());

					Result.InferredPayloadCount += 1;
				} else {
					Result.PayloadOrigins.insert(
						Key.to_string(),
						PayloadOrigin::Authored {
							Reason: Reason.clone(),
							Provenance: Provenance.clone(),
						},
					);

					Result.AuthoredPayloadCount += 1;

					Result.Exceptions.push(Exception {
						Key: Key.to_string(),
						Kind: "PayloadShape".to_string(),
						Value: Kind.to_string(),
						Reason,
						Provenance,
					});
				}
			}

			continue;
		}

		let Targets: Vec<String> = if Key.contains('/') {
			if Upstream.contains_key(Key) {
				vec![Key.to_string()]
			} else {
				Vec::new()
			}
		} else {
			Upstream
				.keys()
				.filter(|Candidate| Candidate.ends_with(&format!("/{Key}")))
				.cloned()
				.collect()
		};

		if Targets.is_empty() {
			Result.Errors.push(format!(
				"PayloadShapes.{Key}: stale payload mapping; no upstream MainThread method matches"
			));

			continue;
		}

		if Targets.len() > 1 {
			Result.Errors.push(format!(
				"PayloadShapes.{Key}: ambiguous bare method matches {}; use a shape-qualified key",

				Targets.join(", ")
			));

			continue;
		}

		let TargetKey = &Targets[0];

		let Some((Shape, MethodKey, Fact)) = Upstream.get(TargetKey) else {
			continue;
		};

		let Some(Clean) =
			CleanPayload(Key, Mapping, &Params(Fact), &mut Result.Errors)
		else {
			continue;
		};

		let Derived = InferPayload(Shape, MethodKey, Fact, Index);

		let DerivedMatches = Derived
			.as_ref()
			.map(|(Value_, _)| PayloadEquals(Mapping, Value_))
			.unwrap_or(false);

		if DerivedMatches {
			if let Some((_, Evidence)) = Derived {
				Result.PayloadOrigins.insert(
					Key.to_string(),
					PayloadOrigin::Derived { Evidence },
				);

				Result.InferredPayloadCount += 1;
			}
		} else {
			Result.PayloadOrigins.insert(
				Key.to_string(),
				PayloadOrigin::Authored {
					Reason: Reason.clone(),
					Provenance: Provenance.clone(),
				},
			);

			Result.AuthoredPayloadCount += 1;

			Result.Exceptions.push(Exception {
				Key: Key.to_string(),
				Kind: "PayloadShape".to_string(),
				Value: Kind.to_string(),
				Reason,
				Provenance,
			});
		}

		PayloadByKey.insert(TargetKey.clone(), Clean.clone());

		PayloadByMethod.insert(MethodKey.clone(), Clean);
	}

	for (Key, (Shape, Method, Fact)) in &Upstream {
		if PayloadByKey.contains_key(Key)
			|| PayloadByMethod.contains_key(Method)
		{
			continue;
		}

		if let Some((Value_, Evidence)) =
			InferPayload(Shape, Method, Fact, Index)
		{
			PayloadByKey.insert(Key.clone(), Value_.clone());

			PayloadByMethod.insert(Method.clone(), Value_);

			Result
				.PayloadOrigins
				.insert(Key.clone(), PayloadOrigin::Derived { Evidence });

			Result.InferredPayloadCount += 1;
		}
	}

	Result.PayloadByKey = PayloadByKey;

	Result.PayloadByMethod = PayloadByMethod;

	Result.LegacyAliasCount = Result.LegacyPayloadAliases.len();

	Validate_Ownership_Policy(&Upstream, Policy, &mut Result);

	if !Result.Errors.is_empty() {
		return Err(format!(
			"MainThread protocol policy inference failed with {} error(s):\n- {}",
			Result.Errors.len(),
			Result.Errors.join("\n- ")
		));
	}

	Ok(Result)
}


use super::ShapeMethods::Fn as ShapeMethods;
use super::ShapeFiles::Fn as ShapeFiles;
use super::DeriveAmbiguousNames::Fn as DeriveAmbiguousNames;
use super::DeriveSCMSurfaces::Fn as DeriveSCMSurfaces;
use super::DefaultWire::Fn as DefaultWire;
use super::WireCandidates::Fn as WireCandidates;
use super::Params::Fn as Params;
use super::InferPayload::Fn as InferPayload;
use super::PayloadEquals::Fn as PayloadEquals;
use super::ProvenancePath::Fn as ProvenancePath;
use super::Validate_Ownership_Policy::Fn as Validate_Ownership_Policy;
use super::LegacyRowsWire::Fn as LegacyRowsWire;
use super::CleanPayload::Fn as CleanPayload;
use super::WireOrigin::Enum as WireOrigin;
use super::PayloadOrigin::Enum as PayloadOrigin;
use super::Exception::Struct as Exception;
use super::Inference::Struct as Inference;
use super::MountainIndex::Struct as MountainIndex;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
