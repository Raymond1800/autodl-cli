# autodl_cli Design

A Rust CLI for managing AutoDL application instances via the official
`https://www.autodl.art` app API.

## Goals

- Cover all 7 endpoints documented at https://www.autodl.art/docs/app_api/:
  create, list, snapshot (details), status, power_on, power_off, release.
- Ergonomic terminal UX with machine-readable output on demand.
- No runtime deps beyond a single static binary.

## Non-Goals (YAGNI)

- Managing non-application instances (the API path `/dev/instance/pro/` is
  scoped to application instances only).
- Selecting billing modes other than pay-as-you-go (API default).
- Base URL override (hardcoded; can add later).
- Caching, polling, or watch commands.
- TUI / shell completion (can add later).

## Tech Stack

| Concern        | Crate              |
| -------------- | ------------------ |
| CLI parsing    | `clap` v4 (derive) |
| Async runtime  | `tokio`            |
| HTTP client    | `reqwest` (rustls) |
| Serialization  | `serde`, `serde_json` |
| Tables         | `comfy-table`      |
| Errors         | `anyhow`           |
| Config paths   | `dirs`             |
| Mock HTTP      | `wiremock` (dev)   |

## Project Layout

```
src/
  main.rs           # entry point, clap parsing
  client.rs         # HTTP client wrapper, all 7 API endpoints
  config.rs         # token loading (env var -> config file)
  models.rs         # request/response serde structs
  output.rs         # table + JSON formatting
  commands/
    create.rs
    list.rs
    info.rs
    status.rs
    power.rs        # start / stop
    release.rs
    login.rs
```

## Command Surface

Top-level verb style (like docker / kubectl):

```
autodl_cli login <token>                      # save token to config file
autodl_cli list [--page N] [--size N]         # POST /pro/list
autodl_cli create [options]                   # POST /pro/create
autodl_cli info <instance-id>                 # GET  /pro/snapshot
autodl_cli status <instance-id>               # GET  /pro/status
autodl_cli start <instance-id>                # POST /pro/power_on
autodl_cli stop <instance-id>                 # POST /pro/power_off
autodl_cli rm <instance-id> [--yes]           # POST /pro/release
```

### Global flags

- `--json` - emit raw JSON envelope instead of a table.
- `--token <token>` - override token for this invocation.

### `create` options (all map 1:1 to the API body)

| Flag              | API field                   | Required | Default |
| ----------------- | --------------------------- | -------- | ------- |
| `--application`   | `application_uuid`          | yes      | -       |
| `--gpu-spec`      | `gpu_spec_uuid`             | yes      | -       |
| `--gpus`          | `req_gpu_amount`            | no       | 1       |
| `--disk`          | `expand_system_disk_by_gb`  | no       | 0       |
| `--app-version`   | `application_version`       | no       | `latest`|
| `--region`        | `data_center_list` (repeat) | no       | none    |
| `--name`          | `instance_name`             | no       | none    |
| `--dry-run`       | -                           | no       | -       |

### Known GPU spec IDs (for help text only, not enforced)

| Display        | Spec ID        |
| -------------- | -------------- |
| H800-80G       | `h800`         |
| 4090-48G       | `v-48g`        |
| PRO6000-96G    | `pro6000-p`    |
| vGPU-32G       | `v-32g-p`      |
| vGPU-48G-350W  | `v-48g-350w`   |
| 5090-32G       | `5090-p`       |

## Token Resolution

First wins:

1. `--token` CLI flag
2. `AUTODL_TOKEN` environment variable
3. `~/.config/autodl_cli/config.toml` (written by `login`)

Missing token -> exit code 2 with guidance.

Config file is minimal TOML:
```toml
token = "..."
```

## Error Handling

- Network / non-2xx HTTP -> exit 1, `Error: <message>`.
- API `code: "Success"` -> proceed.
- API `code` anything else -> exit 1, `Error: <msg> (request_id: <id>)`.

## Output Behavior

- `list` - table with columns `UUID`, `Name`, `Status`, `GPUs`, `GPU Spec`,
  `Region`, `App`, `Created`. `--json` prints full envelope.
- `info` - key/value table (SSH command, Jupyter URL, root password, ports,
  GPU name, prices, usage metrics). `--json` prints full snapshot.
- `status` - status string only (e.g. `running`). `--json` prints envelope.
- `create` - new instance UUID. `--json` prints envelope.
- `start` / `stop` - `OK` + instance ID.
- `rm` - prompts unless `--yes`; prints `OK` + instance ID.

## Testing

1. **Pure-function** - serde round-trip on sample responses from the docs;
   table renderer golden output.
2. **Client** - `wiremock` in-process mock server per endpoint; assert parsed
   result, auth header, and error cases (non-Success code, HTTP 5xx, network
   failure).

No tests hit `autodl.art`. A `docs/manual-smoke.md` lists the commands for
hand verification against a real account.

### Done bar

- `cargo build` clean, no warnings
- `cargo test` green
- `cargo clippy -- -D warnings` clean
- `autodl_cli list --json` works against a real token (if provided; else
  documented as unverified)
