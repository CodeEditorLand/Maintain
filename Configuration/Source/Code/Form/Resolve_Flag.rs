//! # Code::Form::Resolve_Flag: resolve one rail flag to its capability
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Flag:&str) -> Result<(), String>`: resolve one rail flag
//!   to its capability, rail state and subscription.
//!
//! ## Limits
//!
//! - One leaf of `Code::Form`; the parent module owns the shared contract.

/// Resolve one rail flag to its capability, rail state and subscription.
pub(crate) fn Fn(Store: &Path, Flag: &str) -> Result<(), String> {
	let Capabilities = M!(Store::Contract::Capability::Read(Store) |> Default);

	let Feature = Compositional::Cfg::Capability::Feature_From_Flag::Fn(Flag);

	let Capability = Capabilities
		.iter()
		.find(|Each| Each.Feature == Feature || Each.ID == Feature);

	let Subscriptions =
		M!(Store::Projection::Subscription::Read(Store) |> Default);

	let Subscribed = Subscriptions
		.iter()
		.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag);

	let Rails = M!(Store::Flow::Rail::Read(Store) |> Default);

	match Capability {
		Some(One) => {
			let Rail = Rails
				.iter()
				.find(|Each| Each.ID == format!("Capability/{}", One.ID))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			println!(
				"when(\"{Flag}\") → capability={} provided_by={} compiled={} \
				 rail={} subscribed={}",
				One.ID, One.Provided_By, One.Compiled, Rail, Subscribed
			);
		},

		None => {
			println!(
				"hole: `{Flag}` names no capability \
				 (subscribed={Subscribed}); known flags: {}",
				Capabilities
					.iter()
					.map(|Each| {
						Compositional::Cfg::Capability::Capability_Name::Fn(
							&Each.Feature,
						)
					})
					.collect::<Vec<_>>()
					.join(", ")
			)
		},
	}

	Ok(())
}

use std::path::Path;
