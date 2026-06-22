# autodl_cli

`autodl_cli` is a small command-line client for the [AutoDL application-instance
API](https://www.autodl.art/docs/app_api/). It wraps the seven endpoints under
`/api/v1/adl_dev/dev/instance/pro/` (list, create, snapshot, status, power_on,
power_off, release) plus a `login` command for token storage, and renders
results as human-readable tables or raw JSON for scripting.

## Install

```bash
# Build and install into ~/.cargo/bin
cargo install --path .

# Or build a release binary and use it directly
cargo build --release
./target/release/autodl_cli --help
```

## Quick start

```bash
autodl_cli login <token>          # save token to ~/.config/autodl_cli/config.toml
autodl_cli list                   # show running instances as a table
autodl_cli status pro-76576c61fdf1   # print one instance's status
```

## Commands

| Command                                   | Description                                         |
| ----------------------------------------- | --------------------------------------------------- |
| `autodl_cli login <token>`                | Save the API token to the config file.              |
| `autodl_cli list [--page N] [--size N]`   | List instances as a table.                          |
| `autodl_cli create --application <uuid> --gpu-spec <id>` | Create an instance (see options below). |
| `autodl_cli info <instance-id>`           | Show instance snapshot (SSH, Jupyter, prices).      |
| `autodl_cli status <instance-id>`         | Print the status string (e.g. `running`).           |
| `autodl_cli start <instance-id>`          | Power on. Prints `OK`.                              |
| `autodl_cli stop <instance-id>`           | Power off. Prints `OK`.                             |
| `autodl_cli rm <instance-id> [--yes/-y]`  | Release (delete); prompts unless `--yes`.           |

### `create` options

| Flag             | API field                | Required | Default |
| ---------------- | ------------------------ | -------- | ------- |
| `--application`  | `application_uuid`       | yes      | -       |
| `--gpu-spec`     | `gpu_spec_uuid`          | yes      | -       |
| `--gpus`         | `req_gpu_amount`         | no       | `1`     |
| `--disk`         | `expand_system_disk_by_gb` | no     | `0`     |
| `--app-version`  | `application_version`    | no       | `latest`|
| `--region`       | `data_center_list`       | no       | empty   |
| `--name`         | `instance_name`          | no       | none    |
| `--dry-run`      | print body, no HTTP call | no       | off     |

## Token resolution

First match wins:

1. `--token <value>` CLI flag (global, any subcommand).
2. `AUTODL_TOKEN` environment variable.
3. `~/.config/autodl_cli/config.toml` (written by `login`), a one-line file:
   `token = "..."`.

If none is found, the CLI exits non-zero with a guidance message.

## Output formats

By default, `list` and `info` render tables; `status`/`create`/`start`/`stop`/
`rm` print short strings. Pass `--json` (global flag) to emit raw JSON for
scripting - `list --json` returns the full `Envelope<List>`, `info --json` the
full `Snapshot`, etc.

## GPU spec IDs

These come from the API docs appendix and are passed verbatim to
`--gpu-spec`; the CLI does not validate them.

| Display       | Spec ID      |
| ------------- | ------------ |
| H800-80G      | `h800`       |
| 4090-48G      | `v-48g`      |
| PRO6000-96G   | `pro6000-p`  |
| vGPU-32G      | `v-32g-p`    |
| vGPU-48G-350W | `v-48g-350w` |
| 5090-32G      | `5090-p`     |

## License

TBD.
