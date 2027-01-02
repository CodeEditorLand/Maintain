//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part01: authored `CelServicesProbe` bag keys 1-17 of 136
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
				Name:"Notification".to_string(),

				TS:"\tNotification?: {\n\t\tnotify?: (Options: unknown) => void;\n\n\t\terror?: (Message: string) => void;\n\n\t\twarn?: (Message: string) => void;\n\n\t\tinfo?: (Message: string) => void;\n\t};".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"notificationService".to_string(),
					Symbol:"INotificationService".to_string(),
					Module:"vs/platform/notification/common/notification.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"fd3e8400e55df3c5c1f5d741cf2694dcaa96393dd1758ab66fef91f2a21d63c8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"QuickInput".to_string(),

				TS:"\tQuickInput?: {\n\t\tcreateInputBox?: () => InputBoxLike;\n\n\t\tcreateQuickPick?: () => QuickPickLike;\n\t};".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"quickInputService".to_string(),
					Symbol:"IQuickInputService".to_string(),
					Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
					Line:Some(962),
					SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"QuickInputService".to_string(),

				TS:"\tQuickInputService?: CelServicesProbe[\"QuickInput\"];".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"quickInputService".to_string(),
					Symbol:"IQuickInputService".to_string(),
					Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
					Line:Some(962),
					SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Progress".to_string(),

				TS:"\tProgress?: {\n\t\twithProgress?: (\n\t\t\tOptions: { location: number; title: string; cancellable?: boolean },\n\n\t\t\tTask: (Report: {\n\t\t\t\treport(Value: { message?: string; increment?: number }): void;\n\t\t\t}) => Promise<void>,\n\n\t\t\tOnCancel?: () => void,\n\t\t) => unknown;\n\t};".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"progressService".to_string(),
					Symbol:"IProgressService".to_string(),
					Module:"vs/platform/progress/common/progress.ts".to_string(),
					Line:Some(16),
					SourceSHA256:"abf29e38646a88935f3a746687682ad874aca55add77fa9d04546e9c88a446b2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"ProgressService".to_string(),

				TS:"\tProgressService?: CelServicesProbe[\"Progress\"];".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"progressService".to_string(),
					Symbol:"IProgressService".to_string(),
					Module:"vs/platform/progress/common/progress.ts".to_string(),
					Line:Some(16),
					SourceSHA256:"abf29e38646a88935f3a746687682ad874aca55add77fa9d04546e9c88a446b2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Terminal".to_string(),

				TS:"\tTerminal?: {\n\t\tonDidChangeActiveInstance?: (\n\t\t\tCallback: (Instance: { instanceId?: number } | undefined) => void,\n\t\t) => unknown;\n\t};".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalService".to_string(),
					Symbol:"ITerminalService".to_string(),
					Module:"vs/workbench/contrib/terminal/browser/terminal.ts".to_string(),
					Line:Some(40),
					SourceSHA256:"5a368b4e1e5448142ae2b93afc0dbf56aaf0de23c22e96348bbb79dade329af2".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalLinkProvider".to_string(),

				TS:"\t/** `ITerminalLinkProviderService` from `vs/workbench/contrib/terminalContrib/links/browser/links.js`. */\n\tTerminalLinkProvider?: CelTerminalLinkProviderServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalLinkProviderService".to_string(),
					Symbol:"ITerminalLinkProviderService".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/links/browser/links.ts".to_string(),
					Line:Some(19),
					SourceSHA256:"f66e287241a744265aa2f47cff59d074303977e7e188ecacc665f47d7f43a25a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalLinkProviderService".to_string(),

				TS:"\tTerminalLinkProviderService?: CelTerminalLinkProviderServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalLinkProviderService".to_string(),
					Symbol:"ITerminalLinkProviderService".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/links/browser/links.ts".to_string(),
					Line:Some(19),
					SourceSHA256:"f66e287241a744265aa2f47cff59d074303977e7e188ecacc665f47d7f43a25a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalCompletion".to_string(),

				TS:"\t/** `ITerminalCompletionService` from `vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.js`. */\n\tTerminalCompletion?: CelTerminalCompletionServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalCompletionService".to_string(),
					Symbol:"ITerminalCompletionService".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts".to_string(),
					Line:Some(27),
					SourceSHA256:"e321474f65943ce8a2e9ef41e6096d86e16c6f1dac8fccc6bc79d56c6cfb6d95".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalCompletionService".to_string(),

				TS:"\tTerminalCompletionService?: CelTerminalCompletionServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalCompletionService".to_string(),
					Symbol:"ITerminalCompletionService".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts".to_string(),
					Line:Some(27),
					SourceSHA256:"e321474f65943ce8a2e9ef41e6096d86e16c6f1dac8fccc6bc79d56c6cfb6d95".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalQuickFix".to_string(),

				TS:"\t/** `ITerminalQuickFixService` from `vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.js`. */\n\tTerminalQuickFix?: CelTerminalQuickFixServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalQuickFixService".to_string(),
					Symbol:"ITerminalQuickFixService".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"712ddec5965143ef2111a39b6eb505a0a7549c35537de2b7af529aef670bb501".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalQuickFixService".to_string(),

				TS:"\tTerminalQuickFixService?: CelTerminalQuickFixServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalQuickFixService".to_string(),
					Symbol:"ITerminalQuickFixService".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"712ddec5965143ef2111a39b6eb505a0a7549c35537de2b7af529aef670bb501".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalProfile".to_string(),

				TS:"\t/** `ITerminalProfileService` from `vs/workbench/contrib/terminal/common/terminal.js`. */\n\tTerminalProfile?: CelTerminalProfileServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalProfileService".to_string(),
					Symbol:"ITerminalProfileService".to_string(),
					Module:"vs/workbench/contrib/terminal/common/terminal.ts".to_string(),
					Line:Some(67),
					SourceSHA256:"4eb7c765c3b42b577d726ff9edf62b35013fc3eddbbd72582f5331015fc22235".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TerminalProfileService".to_string(),

				TS:"\tTerminalProfileService?: CelTerminalProfileServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"terminalProfileService".to_string(),
					Symbol:"ITerminalProfileService".to_string(),
					Module:"vs/workbench/contrib/terminal/common/terminal.ts".to_string(),
					Line:Some(67),
					SourceSHA256:"4eb7c765c3b42b577d726ff9edf62b35013fc3eddbbd72582f5331015fc22235".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Tunnel".to_string(),

				TS:"\tTunnel?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"tunnelService".to_string(),
					Symbol:"ITunnelService".to_string(),
					Module:"vs/platform/tunnel/common/tunnel.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"27186a270e9fd94da6bbde33c3c62386bee8703cb3c31520a5789c23dab32f7a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TunnelService".to_string(),

				TS:"\tTunnelService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"tunnelService".to_string(),
					Symbol:"ITunnelService".to_string(),
					Module:"vs/platform/tunnel/common/tunnel.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"27186a270e9fd94da6bbde33c3c62386bee8703cb3c31520a5789c23dab32f7a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Statusbar".to_string(),

				TS:"\tStatusbar?: CelStatusbarServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"statusbarService".to_string(),
					Symbol:"IStatusbarService".to_string(),
					Module:"vs/workbench/services/statusbar/browser/statusbar.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"4237db95f7c771035d8fac3a37572909423cc18c4c796d1d00b2c97a0c06c9c3".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
