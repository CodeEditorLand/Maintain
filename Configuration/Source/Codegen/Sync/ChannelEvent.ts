// Channel-event bridge rows derived from SkyEvent.rs (wires),
// Channel.rs (channel registry + Route aliases/predicates) and Mountain
// sky:// emit sites. Payload reshapers (Map) stay authored in ChannelEvent.ts.

export type ChannelEventBridgeRow = {

	readonly Channel: string;
};

export const ChannelEventRows: Readonly<
	Record<string, Readonly<Record<string, ChannelEventBridgeRow>>>
> = {};
