//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part02: authored `CelServicesProbe` bag keys 18-34 of 136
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
				Name:"Commands".to_string(),

				TS:"\tCommands?: CelCommandServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/commands/common/commands.ts#ICommandRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/commands/common/commands.ts".to_string(),
					Line:Some(58),
					SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CommandService".to_string(),

				TS:"\tCommandService?: CelCommandServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"commandService".to_string(),
					Symbol:"ICommandService".to_string(),
					Module:"vs/platform/commands/common/commands.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CommandRegistry".to_string(),

				TS:"\tCommandRegistry?: CelCommandRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/commands/common/commands.ts#ICommandRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/commands/common/commands.ts".to_string(),
					Line:Some(58),
					SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Search".to_string(),

				TS:"\tSearch?: CelSearchServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"searchService".to_string(),
					Symbol:"ISearchService".to_string(),
					Module:"vs/workbench/services/search/common/search.ts".to_string(),
					Line:Some(45),
					SourceSHA256:"3bfcbfce5f2827e8739e7f4257bd6ab406ceefa9b6162259108336a9ee7efdc7".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Views".to_string(),

				TS:"\tViews?: CelViewsServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"viewsService".to_string(),
					Symbol:"IViewsService".to_string(),
					Module:"vs/workbench/services/views/common/viewsService.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"5260146f5064ed2b747ffaf68ec234de48562539ab28c99e365b6698f67d8033".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ViewsService".to_string(),

				TS:"\tViewsService?: CelViewsServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"viewsService".to_string(),
					Symbol:"IViewsService".to_string(),
					Module:"vs/workbench/services/views/common/viewsService.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"5260146f5064ed2b747ffaf68ec234de48562539ab28c99e365b6698f67d8033".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TreeViewByViewID".to_string(),

				TS:"\tTreeViewByViewID?: (ViewId: string) => CelTreeViewLike | null;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/common/views.ts#ITreeView".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/common/views.ts".to_string(),
					Line:Some(736),
					SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"URI".to_string(),

				TS:"\tURI?: CelURICtorLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/uri.ts#URI".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/uri.ts".to_string(),
					Line:Some(102),
					SourceSHA256:"c2460b3bd03c2a9d49e2069fb55141a45c67709cf9d686a4ff385dfb9fb04a70".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Output".to_string(),

				TS:"\tOutput?: CelOutputServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"outputService".to_string(),
					Symbol:"IOutputService".to_string(),
					Module:"vs/workbench/services/output/common/output.ts".to_string(),
					Line:Some(71),
					SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"OutputService".to_string(),

				TS:"\tOutputService?: CelOutputServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"outputService".to_string(),
					Symbol:"IOutputService".to_string(),
					Module:"vs/workbench/services/output/common/output.ts".to_string(),
					Line:Some(71),
					SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"OutputChannelRegistry".to_string(),

				TS:"\tOutputChannelRegistry?: CelOutputChannelRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/output/common/output.ts#IOutputChannelRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/output/common/output.ts".to_string(),
					Line:Some(245),
					SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Decorations".to_string(),

				TS:"\tDecorations?: CelDecorationsServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IFileDecorationsService".to_string(),
					Symbol:"IDecorationsService".to_string(),
					Module:"vs/workbench/services/decorations/common/decorations.ts".to_string(),
					Line:Some(14),
					SourceSHA256:"1e4e724e7ac87a549c6d1a6b3e0d36a202faa7360551f5d9728ff12cdb4f34fb".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"DecorationsService".to_string(),

				TS:"\tDecorationsService?: CelDecorationsServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IFileDecorationsService".to_string(),
					Symbol:"IDecorationsService".to_string(),
					Module:"vs/workbench/services/decorations/common/decorations.ts".to_string(),
					Line:Some(14),
					SourceSHA256:"1e4e724e7ac87a549c6d1a6b3e0d36a202faa7360551f5d9728ff12cdb4f34fb".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Editor".to_string(),

				TS:"\tEditor?: CelEditorServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"editorService".to_string(),
					Symbol:"IEditorService".to_string(),
					Module:"vs/workbench/services/editor/common/editorService.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"7c10e22f0c39ffbfd1bdd765bb5f009e4ed22eecbf7b060b918cd88706d81a86".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"EditorService".to_string(),

				TS:"\tEditorService?: CelEditorServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"editorService".to_string(),
					Symbol:"IEditorService".to_string(),
					Module:"vs/workbench/services/editor/common/editorService.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"7c10e22f0c39ffbfd1bdd765bb5f009e4ed22eecbf7b060b918cd88706d81a86".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"EditorGroups".to_string(),

				TS:"\t/** `IEditorGroupsService`: live editor groups; Sky closes tabs/groups through it. */\n\tEditorGroups?: CelEditorGroupsServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"editorGroupsService".to_string(),
					Symbol:"IEditorGroupsService".to_string(),
					Module:"vs/workbench/services/editor/common/editorGroupsService.ts".to_string(),
					Line:Some(22),
					SourceSHA256:"ce45e96dbad1db272f67fd448dda4dd2cf2b4cb6e8c2123659fc61688aa4fadd".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Models".to_string(),

				TS:"\tModels?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"modelService".to_string(),
					Symbol:"IModelService".to_string(),
					Module:"vs/editor/common/services/model.ts".to_string(),
					Line:Some(14),
					SourceSHA256:"edb3734e6e785d50f22fc1fd84c9aa93c51683015148051d6ceb644d006300a0".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
