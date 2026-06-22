# Manual smoke checklist

The unit and integration tests prove wiring against a `wiremock` mock server.
This document is the checklist for hitting the **real** AutoDL API at
`https://www.autodl.art`.

## Prerequisites

- A real AutoDL account and an API token from the
  [AutoDL console](https://www.autodl.com) (Account -> API token).

## Set the token

Either persist it for future runs:

```bash
cargo run -- login <token>
```

or export it just for this shell:

```bash
export AUTODL_TOKEN=<token>
```

## Checklist

Each item is one command plus what to verify. Replace `pro-<id>` with a real
instance UUID from `list`.

1. **`cargo run -- list`** - a table renders with real instances, or the
   "no instances" / empty-list path is exercised without error.
2. **`cargo run -- list --json | jq .`** - the output parses as JSON and
   contains `code`, `data.list`, `request_id`.
3. **`cargo run -- info pro-<id>`** - snapshot table shows the SSH command,
   root password, Jupyter URL, GPU name, and prices.
4. **`cargo run -- status pro-<id>`** - prints the status string (e.g.
   `running`, `shutdown`).
5. **`cargo run -- create --application <uuid> --gpu-spec pro6000-p --dry-run`**
   - prints the serialized request body and makes **no** HTTP call (no
   instance is created).
6. **`cargo run -- stop pro-<id>`** then **`cargo run -- start pro-<id>`** - both
   print `OK` (or the live-API acknowledgement shape).
7. **`cargo run -- rm pro-<id>`** on a disposable test instance - prompts for
   confirmation; `--yes` (or `-y`) skips the prompt and prints `OK`.

## Verification status (this build)

Verified by automated tests (mock server, not live API):

- Auth header sent on every request (`client::tests::auth_header_is_sent`).
- Non-Success `code` surfaces `msg` + `request_id` in the error
  (`non_success_code_is_an_error`, `api_error_surfaces_msg_and_request_id`).
- Response parsing for list / create / status / snapshot / power / release.
- End-to-end CLI wiring for `list`, `list --json`, `create`, `create --dry-run`,
  and the missing-token exit path (`tests/cli_mock.rs`).
- `--help` lists all 8 subcommands and a bare invocation exits non-zero
  (`tests/smoke.rs`).

**Needs live verification** (no real token available during this build):

- All seven checklist items above.
- Specifically, the GET-with-body question: the API docs show `snapshot` and
  `status` as `GET` with a request body. `reqwest` does not send bodies on GET
  cleanly, so the client sends `instance_uuid` as a query parameter instead
  (see `src/client.rs`). If the live API rejects query-param form, the
  `get_snapshot` and `get_status` methods will need to be revisited (likely
  switching to POST or hand-rolling the GET body).
