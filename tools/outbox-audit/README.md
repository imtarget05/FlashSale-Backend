# Payment outbox audit

This Rust CLI checks the creation and refund event counts for a PostgreSQL payment snapshot. It reads tab-separated rows from stdin and reports violations by line number. The export contains status and counts only.

| Payment status | Expected creation events | Expected refund events |
| --- | ---: | ---: |
| Succeeded | 1 | 0 |
| Refunded | 1 | 1 |

`snapshot.sql` uses the repository's outbox key and routing conventions, including the `:refund` suffix. It expects the creation and refund records to remain in the outbox. Run it against a local lab with a read-only PostgreSQL connection. The query covers successful and refunded payments and verifies persisted records. Broker delivery and orphaned events require separate checks.

## Run

From the repository root, using a local PostgreSQL connection configured for `psql`:

```sh
psql -X -qAt -F "$(printf '\t')" -v ON_ERROR_STOP=1 \
  -f tools/outbox-audit/snapshot.sql > snapshot.tsv &&
cargo run --locked --manifest-path tools/outbox-audit/Cargo.toml < snapshot.tsv
```

Exit codes are 0 for a valid snapshot, 1 for a count violation and 2 for invalid input or an empty snapshot. Each input line is processed independently. Runtime is linear in the number of exported rows, with memory bounded by the longest input line. These bounds apply to the CLI. PostgreSQL incurs its own join and sort costs.

## Verification

Run these commands from this directory:

```sh
cargo fmt --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
```

Local verification on 28 November 2026 passed six CLI integration tests. A separate PostgreSQL 15.19 smoke test used the Java service's V1 migration and synthetic payment rows. A succeeded and a refunded payment both passed, and a declined payment was excluded by the query. Deleting the refunded payment's refund event produced one violation and exit code 1.

## Interview walkthrough

1. Explain why a transactional outbox can preserve database state across retries while a separate check is needed for delivery to a broker.
2. Run the checker on one succeeded payment and one refunded payment. Remove a refund count from the fixture and explain the new exit code.
3. Explain how `BufRead`, the borrowed input fields and `Result` keep parsing and error handling simple. Describe how you would handle an archived outbox or another routing convention.
