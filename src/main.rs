mod client;
mod commands;
mod config;
mod models;
mod output;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "autodl-cli", version, about = "Manage AutoDL application instances")]
struct Cli {
    /// Output raw JSON instead of a table
    #[arg(long, global = true)]
    json: bool,

    /// Override the API token
    #[arg(long, global = true)]
    token: Option<String>,

    /// Override the API base URL (for testing)
    #[arg(long, global = true, hide = true)]
    base_url: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Save the API token to the config file
    Login { token: String },
    /// List instances
    List {
        #[arg(long, default_value_t = 1)] page: u32,
        #[arg(long, default_value_t = 20)] size: u32,
    },
    /// Create an instance
    Create {
        #[arg(long)] application: String,
        #[arg(long)] gpu_spec: String,
        #[arg(long, default_value_t = 1)] gpus: u32,
        #[arg(long, default_value_t = 0)] disk: u32,
        #[arg(long, default_value = "latest")] app_version: String,
        #[arg(long = "region")] regions: Vec<String>,
        #[arg(long)] name: Option<String>,
        #[arg(long, default_value_t = false)] dry_run: bool,
    },
    /// Show instance details (snapshot)
    Info { instance_id: String },
    /// Show instance status
    Status { instance_id: String },
    /// Power on an instance
    Start { instance_id: String },
    /// Power off an instance
    Stop { instance_id: String },
    /// Release (delete) an instance. Requires --yes or interactive confirmation.
    Rm {
        instance_id: String,
        #[arg(long, short = 'y')] yes: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    if let Command::Login { token } = &cli.command {
        return commands::login::run(token.clone());
    }

    let resolved = config::resolve(cli.token.as_deref())?;
    let client = client::Client::new(resolved.value, cli.base_url);

    match cli.command {
        Command::Login { .. } => unreachable!(),
        Command::List { page, size } => {
            commands::list::run(client, commands::list::Args {
                page_index: page, page_size: size, json: cli.json,
            }).await?;
        }
        Command::Create {
            application, gpu_spec, gpus, disk, app_version, regions, name, dry_run,
        } => {
            let req = models::CreateRequest {
                data_center_list: regions,
                req_gpu_amount: gpus,
                expand_system_disk_by_gb: disk,
                gpu_spec_uuid: gpu_spec,
                application_uuid: application,
                application_version: app_version,
                instance_name: name,
            };
            commands::create::run(client, commands::create::Args {
                req, dry_run, json: cli.json,
            }).await?;
        }
        Command::Info { instance_id } => {
            commands::info::run(client, instance_id, cli.json).await?;
        }
        Command::Status { instance_id } => {
            commands::status::run(client, instance_id, cli.json).await?;
        }
        Command::Start { instance_id } => commands::power::run_on(client, instance_id).await?,
        Command::Stop { instance_id } => commands::power::run_off(client, instance_id).await?,
        Command::Rm { instance_id, yes } => {
            commands::release::run(client, instance_id, yes).await?;
        }
    }
    Ok(())
}
