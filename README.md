# fjell-graph-api · Rust

Query an indexed Item snapshot in Rust. Select fields and traverse relationships subject to authorization, paging and reader limits.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-graph-api/tree/2a948e77f5e712af5c440107c008a68d3f10cd5e) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Select fields across relationships

Start with an account and read entries under its statements. Follow the merchant key on each entry only if the caller can read the merchant. Keep the selected fields, the complete record and the required authorization checks separate.

**Public API** · `Graph`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-graph-api = { git = "https://github.com/fjellgrunn/rust-graph-api", rev = "2a948e77f5e712af5c440107c008a68d3f10cd5e" }
```

[API reference](https://getfjell.com/graph.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-graph) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-graph-api)

## Implementation details

Declare the allowed fields, filters and relationships on the server. Send a JSON
selection to fetch a tree of projections. A contained entry can navigate to its
statement through its key and to a merchant through a separately authorized
reference. Two accounts can safely use the same local entry number when the host
applies the full account policy.

This preview runs on immutable, preloaded Items in input order. Use a stable,
bounded snapshot from a scoped store. The [TypeScript graph](https://github.com/fjellgrunn/graph-api)
also has asynchronous batch readers for databases. The three previews share the
account data, query and expected response. This library has no network listener.

## Try this checkout

```sh
cargo test --locked --all-features
```

Construct `Graph::new(&schema, items)?` then call `graph.query(&request, can_read)?`.
Use `Graph::with_limits` to customize depth, work and scan ceilings.
The policy accepts `&Key` and returns a bool. Invalid input or data returns
`fjell_types::Error`. Run the [example](examples/account.rs).

```sh
cargo run --locked --example account
```

See the [query guide](docs/query.md).

## Component boundary

- Cargo crate `fjell-graph-api` exposes `fjell_graph_api`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related libraries · [types](https://github.com/fjellgrunn/rust-types) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/graph.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-graph-api)
