use crate::client::Client;
use crate::output;
use anyhow::Result;

pub struct Args {
    pub page_index: u32,
    pub page_size: u32,
    pub json: bool,
}

pub async fn run(client: Client, args: Args) -> Result<()> {
    let list = client.list_instances(args.page_index, args.page_size).await?;
    if args.json {
        output::print_json(&list)?;
    } else {
        output::print_instance_list(&list.list);
    }
    Ok(())
}
