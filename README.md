[![Fjell Graph API · Rust. Query records and relationships.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-graph-api.jpg)](https://getfjell.com/graph.html?language=rust)

[Field guide](https://getfjell.com/graph.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-graph) · [Connections](https://getfjell.com/architecture.html?language=rust#part-graph-api) · [Playbook](https://github.com/fjellgrunn/rust-graph-api/blob/2a948e77f5e712af5c440107c008a68d3f10cd5e/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell graph-api for Rust

> Follow relationships in one selection. Let two purchases share one merchant, then remove permission to read the directory and compare the answers.

**Source preview · Rust 1.89+ · Apache-2.0**

Bounded Fjell graph queries over an indexed snapshot of portable Items.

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
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/graph.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-graph-api)
