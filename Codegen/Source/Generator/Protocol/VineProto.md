```proto
// # Vine::Generated::Protocol: generated gRPC proto service/method entries
//
// ## Contract
//
// - `service ExtHostRPC`: one generated shape-level RPC method per resolved
//   `ExtHostRPC/<Shape>` surface, named with the exact VS Code shape name
//   (`Shape` segment after `ExtHostRPC/`); per-method `<Shape>__<method>` RPCs
//   are pruned now that the generated `MainContext` table covers every method.
// - Shapes are sorted; the proto entries and the handler rows come from one
//   row set and digest.
// - `MUST NOT` be edited by hand: Maintain Codegen Protocol writes this file;
//   the next Maintain Codegen Protocol run overwrites it (mechanism:
//   generated output).
//
// ## Limits
//
// - Covers only `ExtHostRPC/*` surfaces derived from the upstream
//   `extHost.protocol.ts` shape names and proxy order.
// - Generic `RPCRequest`/`RPCResponse` envelopes carry the surface payload;
//   message fields are not shape-specific yet.
//
// Schema index: this file declares the generated Vine gRPC proto entries.
```

