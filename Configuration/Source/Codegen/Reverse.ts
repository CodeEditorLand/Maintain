// Source: the authored
// Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts policy, the Rest
// protocol facts and the Mountain/Vine sender scan.
// Do not edit by hand; edit ReversePolicy.ts and run `Maintain Codegen Reverse`.

export interface ReverseRouteRow {
	readonly Key: string;

	readonly Kind: "Notification" | "Request";

	readonly Shape: string;

	readonly Proxy: string;

	readonly Family: string;

	readonly HandlerID: string;

	readonly Source: string;
}

export const ReverseRoutes: readonly ReverseRouteRow[] = [];

export const ReverseRowCount = 0;

export const ReverseRouteCount = 0;

export const ReverseNotificationCount = 0;

export const ReverseRequestCount = 0;
