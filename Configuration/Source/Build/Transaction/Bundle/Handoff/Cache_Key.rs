//! # Build::Transaction::Bundle::Handoff::Cache_Key: Digest the request fields plus `sourceDigest`.

/// Digest the request fields plus `sourceDigest`.
pub(crate) fn Fn(Request:&Request) -> String {

	let mut Parts:Vec<String> = vec![
		Request.Schema.clone(),

		Request.Build_ID.clone(),

		Request.Profile.clone(),

		Request.Route.clone(),

		Request.Variant.clone(),

		Request.Mode.clone(),

		Request.Entry.clone(),

		Request.Out_Directory.clone(),

		Request.Base_URL.clone(),

		Request.Source_Digest.clone(),
	];

	Parts.extend(Request.Shims.iter().cloned());

	Parts.extend(Request.Overlays.iter().cloned());

	Parts.extend(Request.Externals.iter().cloned());

	for (Key, Value) in &Request.Defines {
		Parts.push(format!("{Key}={Value}"));
	}

	Projective::File::Digest_Of::Fn(&Parts.join("|"))
}

use crate::Build::{
	Transaction::Bundle::{
		Contract::{
			Handoff::ContractHandoff as Handoff,
			Request::ContractRequestRow as Request,
		},
		Handoff::{
			Source_Digest::Fn as Source_Digest,
		},
	},
};

use self::Fn as Cache_Key;
