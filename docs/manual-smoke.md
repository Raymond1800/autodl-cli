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
autodl-cli login <token>
```

or export it just for this shell:

```bash
export AUTODL_TOKEN=<token>
```

## Checklist

Each item is one command plus what to verify. Replace `pro-<id>` with a real
instance UUID from `list`.

1. **`autodl-cli list`** - a table renders with real instances, or the
   "no instances" / empty-list path is exercised without error.
2. **`autodl-cli list --json | jq .`** - the output parses as JSON and
   contains the list data and `request_id`.
3. **`autodl-cli info pro-<id>`** - snapshot table shows the SSH command,
   root password, Jupyter URL, GPU name, and prices.
4. **`autodl-cli status pro-<id>`** - prints the status string (e.g.
   `running`, `shutdown`).
5. **`autodl-cli create --application <uuid> --gpu-spec pro6000-p --dry-run`**
   - prints the serialized request body and makes **no** HTTP call (no
   instance is created).
6. **`autodl-cli stop pro-<id>`** then **`autodl-cli start pro-<id>`** - both
   print `OK` (or the live-API acknowledgement shape).
7. **`autodl-cli rm pro-<id>`** on a disposable test instance - prompts for
   confirmation; `--yes` (or `-y`) skips the prompt and prints `OK`.

## Verification status

**Verified against the live API (2026-06-23):**

- `list` returns real instances (`pro-7815c1680dad`, etc.) and renders as
  a table.
- `status pro-<id>` returns the status string (e.g. `shutdown`).
- `info pro-<id>` returns the full snapshot (SSH command, Jupyter URL,
  prices, password).
- Auth format must be `Authorization: <raw-token>` (no `Bearer ` prefix) -
  see `src/client.rs`.

**Verified by automated tests (mock server):**

- Auth header sent on every request (`client::tests::auth_header_is_sent`).
- Non-Success `code` surfaces `msg` + `request_id` in the error
  (`non_success_code_is_an_error`, `api_error_surfaces_msg_and_request_id`).
- Response parsing for list / create / status / snapshot / power / release.
- End-to-end CLI wiring for `list`, `list --json`, `create`, `create --dry-run`,
  and the missing-token exit path (`tests/cli_mock.rs`).
- `--help` lists all 8 subcommands and a bare invocation exits non-zero
  (`tests/smoke.rs`).

**Still unverified against the live API:**

- `create` (real instance creation - costs money, skipped).
- `start` / `stop` / `rm` - destructive or state-changing, skipped.
