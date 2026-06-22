use crate::client::Client;
use crate::output;
use anyhow::Result;

pub async fn run(client: Client, instance_uuid: String, json: bool) -> Result<()> {
    let snap = client.get_snapshot(instance_uuid).await?;
    if json {
        output::print_json(&snap)?;
    } else {
        output::print_snapshot(&snap);
    }
    Ok(())
}
