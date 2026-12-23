# Fjell graph-api for Rust playbooks

## Change the component

1. Keep the schema server-owned. Start with the included account fixture and a request-specific policy.
2. Duplicate entry zero under a second owner. Deny its account and separately deny the merchant directory.
   Verify empty edges and no counts, identifiers or unselected fields from hidden records.
3. Filter and authorize before taking a per-parent page. Make the first matching row invisible.
   Ensure the next offset advances only across visible matches.
4. Reject a bad coordinate, undeclared property or excessive expansion before invoking the policy.
   Try the account → statements → account cycle under a small budget.
5. Compare the JSON result to all three languages by value, including nulls and ordered arrays.
   Use a fresh graph for a changed snapshot and resolve each policy in the current request.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
