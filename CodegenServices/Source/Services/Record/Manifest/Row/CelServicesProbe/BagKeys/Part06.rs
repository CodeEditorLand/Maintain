//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part06: authored `CelServicesProbe` bag keys 86-102 of 136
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
				Name:"ChatService".to_string(),

				TS:"\tChatService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IChatService".to_string(),
					Symbol:"IChatService".to_string(),
					Module:"vs/workbench/contrib/chat/common/chatService/chatService.ts".to_string(),
					Line:Some(2292),
					SourceSHA256:"5fb385bea8655cfb94e002818a84f607f23e001da264a787138e453af0b75e70".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Emitter".to_string(),

				TS:"\tEmitter?: new () => unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/event.ts#Emitter".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/event.ts".to_string(),
					Line:Some(1170),
					SourceSHA256:"ca7ac64d30fe41cbc6911abbcb66bb3598acd1d32cc88342649e09b7a092c6d1".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Disposable".to_string(),

				TS:"\tDisposable?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/lifecycle.ts#IDisposable".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/lifecycle.ts".to_string(),
					Line:Some(312),
					SourceSHA256:"02c05f80cd32275085c014b243a7461fa44c509627401cc7fc087f4db27dcc6c".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ToDisposable".to_string(),

				TS:"\tToDisposable?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/lifecycle.ts#IDisposable".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/lifecycle.ts".to_string(),
					Line:Some(312),
					SourceSHA256:"02c05f80cd32275085c014b243a7461fa44c509627401cc7fc087f4db27dcc6c".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ResourceTree".to_string(),

				TS:"\tResourceTree?: new (...args: unknown[]) => unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/resourceTree.ts#ResourceTree".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/resourceTree.ts".to_string(),
					Line:Some(78),
					SourceSHA256:"455911705a95c2d99284c12f3f67568f45728c7e4e30e95a87eabdfe47cc9000".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"URIIdentity".to_string(),

				TS:"\tURIIdentity?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"IUriIdentityService".to_string(),
					Symbol:"IUriIdentityService".to_string(),
					Module:"vs/platform/uriIdentity/common/uriIdentity.ts".to_string(),
					Line:Some(11),
					SourceSHA256:"9b20fdf6ec5a5fcdcb177de6a59afe3b2d2a2facd3e13a78635709667462e022".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"VSBuffer".to_string(),

				TS:"\tVSBuffer?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/buffer.ts#VSBuffer".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/buffer.ts".to_string(),
					Line:Some(35),
					SourceSHA256:"1d2956e77519d1d2d456107b927df740443c3b02ce790d02bd2485ed1af64e8f".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"WorkbenchTheme".to_string(),

				TS:"\tWorkbenchTheme?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/themes/common/workbenchThemeService.ts#IWorkbenchThemeService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/themes/common/workbenchThemeService.ts".to_string(),
					Line:Some(411),
					SourceSHA256:"7745fe86d200595a80876b2438c51c55c16c3c886a266eebc085c526aeb33c0a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Theme".to_string(),

				TS:"\tTheme?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"themeService".to_string(),
					Symbol:"IThemeService".to_string(),
					Module:"vs/platform/theme/common/themeService.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"6a2b778a6cb55e64715285d0059ecee78451a142cefdab19d233bc8fb2360fcd".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Workspace".to_string(),

				TS:"\tWorkspace?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/workspace/common/workspace.ts#Workspace".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/workspace/common/workspace.ts".to_string(),
					Line:Some(396),
					SourceSHA256:"a9f52efb113f4481c493cb913ca56a024f0a5d1fd8b8c78515a6effdaf7643c1".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"WorkspaceTrust".to_string(),

				TS:"\tWorkspaceTrust?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"workspaceTrustManagementService".to_string(),
					Symbol:"IWorkspaceTrustManagementService".to_string(),
					Module:"vs/platform/workspace/common/workspaceTrust.ts".to_string(),
					Line:Some(62),
					SourceSHA256:"a01de0091a55a23968475eef16a3fa4c65370cf25b618aa8715fb81b279190e8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Lifecycle".to_string(),

				TS:"\tLifecycle?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"lifecycleService".to_string(),
					Symbol:"ILifecycleService".to_string(),
					Module:"vs/workbench/services/lifecycle/common/lifecycle.ts".to_string(),
					Line:Some(10),
					SourceSHA256:"7455f3556b49bd8f525fe007c961629103309fd1a56b8ae307d5f7bf30821cb5".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Layout".to_string(),

				TS:"\tLayout?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"layoutService".to_string(),
					Symbol:"ILayoutService".to_string(),
					Module:"vs/platform/layout/browser/layoutService.ts".to_string(),
					Line:Some(11),
					SourceSHA256:"7dddc80c3b1db7eb363ba263dd7b7dba5168f771ef4fa5f4922cd3b450c83104".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Storage".to_string(),

				TS:"\tStorage?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"storageService".to_string(),
					Symbol:"IStorageService".to_string(),
					Module:"vs/platform/storage/common/storage.ts".to_string(),
					Line:Some(19),
					SourceSHA256:"9a9a4232ac8bbf8c7d96c0522b020e7f85ef45e6c6a4b900af55059b5258d781".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Product".to_string(),

				TS:"\tProduct?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"productService".to_string(),
					Symbol:"IProductService".to_string(),
					Module:"vs/platform/product/common/productService.ts".to_string(),
					Line:Some(9),
					SourceSHA256:"ecee8e20e20f0b0ac4f0dbbb0e9895674d6105eec70a1c80efd6b004eef6f503".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Keybinding".to_string(),

				TS:"\tKeybinding?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"keybindingService".to_string(),
					Symbol:"IKeybindingService".to_string(),
					Module:"vs/platform/keybinding/common/keybinding.ts".to_string(),
					Line:Some(47),
					SourceSHA256:"9117b4f9b1566f70cceaa40f204f6397ce0f67ba151d5179662b3bc3ee910399".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"File".to_string(),

				TS:"\tFile?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"fileService".to_string(),
					Symbol:"IFileService".to_string(),
					Module:"vs/platform/files/common/files.ts".to_string(),
					Line:Some(26),
					SourceSHA256:"c8472cca3f2dde1813d543c2e939248f8b3053c32fd6c79cb9c9dd9470a13819".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
