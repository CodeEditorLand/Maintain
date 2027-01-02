//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Support::SampleFact: one sample upstream MainThread method fact for the derived-row tests

/// Build one sample upstream MainThread method fact.
pub(crate) fn Fn() -> Store::Upstream::VSCodeProtocolMethod::Type {
	Store::Upstream::VSCodeProtocolMethod::Type {
		Owner: "MainThreadSampleShape".to_string(),

		OwnerKind: "Shape".to_string(),

		Method: "$sample".to_string(),

		Channel: "MainThreadSample".to_string(),

		Params: vec![
			Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
				Name: "values".to_string(),

				Type: "string[]".to_string(),

				Optional: false,

				Rest: true,
			},
			Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
				Name: "count".to_string(),

				Type: "number".to_string(),

				Optional: true,

				Rest: false,
			},
		],

		ParamTypes: vec!["SampleType".to_string()],

		Return: "Promise<number>".to_string(),

		ReturnNames: vec!["Promise".to_string()],

		ReturnOptionalThenable: true,

		ReturnVoid: false,

		TypeParams: Vec::new(),

		Event: false,

		Register: false,
	}
}
