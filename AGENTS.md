# Using fjell-graph-api 0.1.0-alpha.1 with an agent

One screen may need owned children and separately permissioned references. A graph selection specifies the shape of that read.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Graph`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Construct the immutable input snapshot and choose limits. Reuse the same selection with distinct request policies. Compare absent edges, fields and order. This crate accepts the Fjell graph format.

**Skip it when appropriate.** A single point lookup returning a fixed view needs no graph traversal.

**First test.** Deny access to the merchant while allowing the entries. No hidden name, raw target body or hidden count may leak through the edge.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell graph-api for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Authorize roots, parents, children and references. Keep the planner ahead of policy calls.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
