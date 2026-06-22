use crate::client::Client;
use anyhow::Result;

pub async fn run(client: Client, instance_uuid: String, json: bool) -> Result<()> {
    let status = client.get_status(instance_uuid).await?;
    if json {
        println!("\"{}\"", status);
    } else {
        println!("{}", status);
    }
    Ok(())
}
