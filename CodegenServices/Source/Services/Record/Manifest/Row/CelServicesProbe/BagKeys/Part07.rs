//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part07: authored `CelServicesProbe` bag keys 103-119 of 136
//!
//! ## Contract
//!
//! - `Fn() -> Vec<BagKey>`: these authored `Services.d.ts` bag keys verbatim in
//!   authored order; `All::Fn` concatenates the parts in order.
//!
//! ## Limits
//!
//! - Data only; `Bag::Fn` owns the row and `Check::Validate::Fn` resolves the
//!   fact references.

pub(crate) fn Fn() -> Vec<BagKey> {
	vec![
			BagKey {
				Name:"FileDialog".to_string(),

				TS:"\t/** `IFileDialogService` from `vs/platform/dialogs/common/dialogs.js`. */\n\tFileDialog?: CelFileDialogServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"fileDialogService".to_string(),
					Symbol:"IFileDialogService".to_string(),
					Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
					Line:Some(545),
					SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"FileDialogService".to_string(),

				TS:"\t/** Canonical alias of `FileDialog`. */\n\tFileDialogService?: CelFileDialogServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"fileDialogService".to_string(),
					Symbol:"IFileDialogService".to_string(),
					Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
					Line:Some(545),
					SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Dialog".to_string(),

				TS:"\t/** `IDialogService` from `vs/platform/dialogs/common/dialogs.js`. */\n\tDialog?: CelDialogServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"dialogService".to_string(),
					Symbol:"IDialogService".to_string(),
					Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
					Line:Some(296),
					SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"DialogService".to_string(),

				TS:"\t/** Canonical alias of `Dialog`. */\n\tDialogService?: CelDialogServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"dialogService".to_string(),
					Symbol:"IDialogService".to_string(),
					Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
					Line:Some(296),
					SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Host".to_string(),

				TS:"\tHost?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"hostService".to_string(),
					Symbol:"IHostService".to_string(),
					Module:"vs/workbench/services/host/browser/host.ts".to_string(),
					Line:Some(13),
					SourceSHA256:"fbbd9b17bd4ea9a7585975fe418fd110c1285c6d0c95824859a2be2422371b30".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Extension".to_string(),

				TS:"\tExtension?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"extensionService".to_string(),
					Symbol:"IExtensionService".to_string(),
					Module:"vs/workbench/services/extensions/common/extensions.ts".to_string(),
					Line:Some(39),
					SourceSHA256:"c71ed7d001729f3973c201363fe8469f520f65884ef5342b824dee2d9195161e".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"PaneComposite".to_string(),

				TS:"\tPaneComposite?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/browser/panecomposite.ts#PaneComposite".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/browser/panecomposite.ts".to_string(),
					Line:Some(27),
					SourceSHA256:"b5d4f0aa7511c29a4dd46acdd680fa63e21f823cc72ed15f1c2adf60a0f7fc50".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ViewDescriptor".to_string(),

				TS:"\tViewDescriptor?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"viewDescriptorService".to_string(),
					Symbol:"IViewDescriptorService".to_string(),
					Module:"vs/workbench/common/views.ts".to_string(),
					Line:Some(612),
					SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Activity".to_string(),

				TS:"\tActivity?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"activityService".to_string(),
					Symbol:"IActivityService".to_string(),
					Module:"vs/workbench/services/activity/common/activity.ts".to_string(),
					Line:Some(32),
					SourceSHA256:"25026b934aa4f5b0575ad42ed28b0e2711d6563b23229f67c5598151c6e93e1d".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ContextKey".to_string(),

				TS:"\tContextKey?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"contextKeyService".to_string(),
					Symbol:"IContextKeyService".to_string(),
					Module:"vs/platform/contextkey/common/contextkey.ts".to_string(),
					Line:Some(2071),
					SourceSHA256:"dedfce79eb9fa2662d0a71e2b87e3514043844a68b24d6cf6e1d5396037d035c".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Clipboard".to_string(),

				TS:"\tClipboard?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"clipboardService".to_string(),
					Symbol:"IClipboardService".to_string(),
					Module:"vs/platform/clipboard/common/clipboardService.ts".to_string(),
					Line:Some(9),
					SourceSHA256:"9bab0ace17d779847031be121a1e064a131a27c88e5960e1a1a65db34e8e541f".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ViewRegistrySnapshot".to_string(),

				TS:"\tViewRegistrySnapshot?: () => {\n\t\tcontainers: number;\n\n\t\tviews: number;\n\n\t\tcontainerSample?: string[];\n\n\t\tviewSample?: string[];\n\t};".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"viewDescriptorService".to_string(),
					Symbol:"IViewDescriptorService".to_string(),
					Module:"vs/workbench/common/views.ts".to_string(),
					Line:Some(612),
					SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"AISettingsSearch".to_string(),

				TS:"\tAISettingsSearch?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IAiSettingsSearchService".to_string(),
					Symbol:"IAiSettingsSearchService".to_string(),
					Module:"vs/workbench/services/aiSettingsSearch/common/aiSettingsSearch.ts".to_string(),
					Line:Some(11),
					SourceSHA256:"f763bcd8e8daea67da6ca4ffab1221f89c9a43d85497d601c3c80f4791f2f7f8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ApplyTestCoverage".to_string(),

				TS:"\tApplyTestCoverage?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"ConfigurationResolver".to_string(),

				TS:"\tConfigurationResolver?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"configurationResolverService".to_string(),
					Symbol:"IConfigurationResolverService".to_string(),
					Module:"vs/workbench/services/configurationResolver/common/configurationResolver.ts".to_string(),
					Line:Some(14),
					SourceSHA256:"ca94ac5981d404024229dd2d8943f43401cded5762714e64d348882ad40396c5".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"DataChannel".to_string(),

				TS:"\tDataChannel?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"dataChannelService".to_string(),
					Symbol:"IDataChannelService".to_string(),
					Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"DataChannelService".to_string(),

				TS:"\tDataChannelService?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"dataChannelService".to_string(),
					Symbol:"IDataChannelService".to_string(),
					Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
