use crate::client::Client;
use crate::models::CreateRequest;
use crate::output;
use anyhow::Result;

pub struct Args {
    pub req: CreateRequest,
    pub dry_run: bool,
    pub json: bool,
}

pub async fn run(client: Client, args: Args) -> Result<()> {
    if args.dry_run {
        output::print_json(&args.req)?;
        return Ok(());
    }
    let id = client.create_instance(args.req).await?;
    if args.json {
        println!("\"{}\"", id);
    } else {
        println!("{}", id);
    }
    Ok(())
}
