//! # StateAuthority::Derived::Rows: build the typed Derived::StateAuthority rows for the redb store

/// Build the typed `Derived::StateAuthority` rows for the redb store.
pub fn Fn(Output: &Output) -> Vec<Store::Derived::Row::DerivedRowType> {
	let SourceDigests: Vec<String> = Output
		.SourceDigests
		.iter()
		.map(|(Path, Digest)| format!("{Path}={Digest}"))
		.collect();

	Output
		.Domains
		.iter()
		.map(|Each| {
			let Mirrors: Vec<&Mirror> = Each.Mirrors.iter().collect();

			let Count = |Prefix: &str| -> u64 {
				Mirrors
					.iter()
					.filter(|Row| Row.Status.starts_with(Prefix))
					.count() as u64
			};

			let Gated = Mirrors
				.iter()
				.filter(|Row| {
					Row.Status.starts_with("gated")
						|| Row.Status.starts_with("disabled")
						|| Row.Status.starts_with("unreachable")
				})
				.count() as u64;

			let Values = vec![
				Column(
					"Authority",
					Store::Derived::Value::DerivedValueEnum::Text(
						Each.Authority.clone(),
					),
				),
				Column(
					"UpstreamServices",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.Services
							.iter()
							.filter_map(|Service| {
								Service.Upstream.as_ref().map(|Upstream| {
									format!(
										"{}={}",
										Service.BagKey, Upstream.Symbol
									)
								})
							})
							.collect(),
					),
				),
				Column(
					"Projections",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.Projections
							.iter()
							.map(|Projection| {
								format!(
									"{}:{}:{}={}:{}",
									Projection.Component,
									Projection.Path,
									Projection.Gate.Symbol,
									Projection
										.Gate
										.Expression
										.clone()
										.unwrap_or_default(),
									Projection.Gate.Present
								)
							})
							.collect(),
					),
				),
				Column(
					"Channels",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.Channels.clone(),
					),
				),
				Column(
					"DomMirrors",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.DomMirrors
							.iter()
							.filter_map(|Mirror| {
								Mirror.DomEvent.as_ref().map(|Event| {
									format!("{}={Event}", Mirror.Channel)
								})
							})
							.collect(),
					),
				),
				Column(
					"RemovedSymbols",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.RemovedSymbols
							.iter()
							.map(|Symbol| Symbol.Symbol.clone())
							.collect(),
					),
				),
				Column(
					"Mirrors",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.Mirrors
							.iter()
							.map(|Mirror| {
								format!("{}={}", Mirror.Symbol, Mirror.Status)
							})
							.collect(),
					),
				),
				Column(
					"InstallSites",
					Store::Derived::Value::DerivedValueEnum::TextList(
						Each.InstallSites
							.iter()
							.map(|Site| {
								format!(
									"{}:{}:{}",
									Site.Symbol,
									Site.Path,
									Site.NativeGatePresent
								)
							})
							.collect(),
					),
				),
				Column(
					"Deleted",
					Store::Derived::Value::DerivedValueEnum::Unsigned(Count(
						"deleted",
					)),
				),
				Column(
					"Gated",
					Store::Derived::Value::DerivedValueEnum::Unsigned(Gated),
				),
				Column(
					"Pending",
					Store::Derived::Value::DerivedValueEnum::Unsigned(Count(
						"pending",
					)),
				),
				Column(
					"ReportOnly",
					Store::Derived::Value::DerivedValueEnum::Unsigned(Count(
						"report-only",
					)),
				),
				Column(
					"SourceDigests",
					Store::Derived::Value::DerivedValueEnum::TextList(
						SourceDigests.clone(),
					),
				),
			];

			Store::Derived::Row::DerivedRowType {
				Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

				Key: Each.Domain.clone(),

				Values,

				Provenance: format!("{Generator}@{Version}"),

				Source_Digest: Output.Digest.clone(),
			}
		})
		.collect()
}

use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Version::Const as Version;
use crate::Derived::Column::Fn as Column;
use crate::Model::Entry::Mirror::Struct::Struct as Mirror;
use crate::Model::Fact::Projection::Struct::Struct as Projection;
use crate::Model::Report::Output::Struct::Struct as Output;
