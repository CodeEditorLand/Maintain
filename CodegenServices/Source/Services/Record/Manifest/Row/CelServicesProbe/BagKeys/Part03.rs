//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part03: authored `CelServicesProbe` bag keys 35-51 of 136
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
				Name:"Notebook".to_string(),

				TS:"\t/** `INotebookService` from `vs/workbench/contrib/notebook/common/notebookService.js`. */\n\tNotebook?: CelNotebookServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"notebookService".to_string(),
					Symbol:"INotebookService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookService.ts".to_string(),
					Line:Some(24),
					SourceSHA256:"3a1175baad0e7bcd0c1f8fb82f1e3a611941b6ceef6260a9ce546bc0506c896e".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookService".to_string(),

				TS:"\tNotebookService?: CelNotebookServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"notebookService".to_string(),
					Symbol:"INotebookService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookService.ts".to_string(),
					Line:Some(24),
					SourceSHA256:"3a1175baad0e7bcd0c1f8fb82f1e3a611941b6ceef6260a9ce546bc0506c896e".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookEditor".to_string(),

				TS:"\t/** `INotebookEditorService` from `vs/workbench/contrib/notebook/browser/services/notebookEditorService.js`. */\n\tNotebookEditor?: CelNotebookEditorServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookEditorWidgetService".to_string(),
					Symbol:"INotebookEditorService".to_string(),
					Module:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"39f0ed62ed3373be60f65250463da151a90791d4f09096bc978554910c12b5ec".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookEditorService".to_string(),

				TS:"\tNotebookEditorService?: CelNotebookEditorServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookEditorWidgetService".to_string(),
					Symbol:"INotebookEditorService".to_string(),
					Module:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"39f0ed62ed3373be60f65250463da151a90791d4f09096bc978554910c12b5ec".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookModelResolver".to_string(),

				TS:"\t/** `INotebookEditorModelResolverService` from `vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.js`. */\n\tNotebookModelResolver?: CelNotebookEditorModelResolverServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookModelResolverService".to_string(),
					Symbol:"INotebookEditorModelResolverService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.ts".to_string(),
					Line:Some(13),
					SourceSHA256:"fa24dfa66fc188dcc19a12017f1c841f316a4705c7cc2aafbecf86a9e82e0797".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookEditorModelResolverService".to_string(),

				TS:"\tNotebookEditorModelResolverService?: CelNotebookEditorModelResolverServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookModelResolverService".to_string(),
					Symbol:"INotebookEditorModelResolverService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.ts".to_string(),
					Line:Some(13),
					SourceSHA256:"fa24dfa66fc188dcc19a12017f1c841f316a4705c7cc2aafbecf86a9e82e0797".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookRendererMessaging".to_string(),

				TS:"\t/** `INotebookRendererMessagingService` from `vs/workbench/contrib/notebook/common/notebookRendererMessagingService.js`. */\n\tNotebookRendererMessaging?: CelNotebookRendererMessagingServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookRendererMessagingService".to_string(),
					Symbol:"INotebookRendererMessagingService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts".to_string(),
					Line:Some(10),
					SourceSHA256:"c9b02b6d789fde4f7c5c94b80efa04f9006b7724fd72fe4e977dbd60127ef92e".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookRendererMessagingService".to_string(),

				TS:"\tNotebookRendererMessagingService?: CelNotebookRendererMessagingServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookRendererMessagingService".to_string(),
					Symbol:"INotebookRendererMessagingService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts".to_string(),
					Line:Some(10),
					SourceSHA256:"c9b02b6d789fde4f7c5c94b80efa04f9006b7724fd72fe4e977dbd60127ef92e".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookKernel".to_string(),

				TS:"\t/** `INotebookKernelService` from `vs/workbench/contrib/notebook/common/notebookKernelService.js`. */\n\tNotebookKernel?: CelNotebookKernelServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookKernelService".to_string(),
					Symbol:"INotebookKernelService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
					Line:Some(111),
					SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"NotebookKernelService".to_string(),

				TS:"\tNotebookKernelService?: CelNotebookKernelServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"INotebookKernelService".to_string(),
					Symbol:"INotebookKernelService".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
					Line:Some(111),
					SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"BulkEdit".to_string(),

				TS:"\tBulkEdit?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IWorkspaceEditService".to_string(),
					Symbol:"IBulkEditService".to_string(),
					Module:"vs/editor/browser/services/bulkEditService.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"42fee7230306281563ed27560b33816381297be09aca5db9e7dde178cd95c5a3".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Languages".to_string(),

				TS:"\tLanguages?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"languageService".to_string(),
					Symbol:"ILanguageService".to_string(),
					Module:"vs/editor/common/languages/language.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"85daeabb5ebf28d5b9ea8573241ccbb70126fad9d65ddada5388f3349f8190bd".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"MainThreadLanguages".to_string(),

				TS:"\t/** Upstream `MainThreadLanguages` delegate from `vs/workbench/api/browser/mainThreadLanguages.js`; Sky forwards the two tokenization queries to it. */\n\tMainThreadLanguages?: Record<string, unknown>;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"LanguageFeatures".to_string(),

				TS:"\tLanguageFeatures?: CelLanguageFeaturesServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"ILanguageFeaturesService".to_string(),
					Symbol:"ILanguageFeaturesService".to_string(),
					Module:"vs/editor/common/services/languageFeatures.ts".to_string(),
					Line:Some(10),
					SourceSHA256:"5844acc736bedea1258aa19a8a45636f80a075c824d61fa3fccc6d2dc03bc4c0".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"WorkspaceSymbolProviderRegistry".to_string(),

				TS:"\t/** Module singleton from `vs/workbench/contrib/search/common/search.js` (provider-only `register`). */\n\tWorkspaceSymbolProviderRegistry?: CelWorkspaceSymbolProviderRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"CallHierarchyProviderRegistry".to_string(),

				TS:"\t/** Module singleton from `vs/workbench/contrib/callHierarchy/common/callHierarchy.js`. */\n\tCallHierarchyProviderRegistry?: CelLanguageFeatureRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TypeHierarchyProviderRegistry".to_string(),

				TS:"\t/** Module singleton from `vs/workbench/contrib/typeHierarchy/common/typeHierarchy.js`. */\n\tTypeHierarchyProviderRegistry?: CelLanguageFeatureRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
