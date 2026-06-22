use crate::client::Client;
use anyhow::Result;

pub async fn run_on(client: Client, instance_uuid: String) -> Result<()> {
    client.power_on(instance_uuid).await?;
    println!("OK");
    Ok(())
}

pub async fn run_off(client: Client, instance_uuid: String) -> Result<()> {
    client.power_off(instance_uuid).await?;
    println!("OK");
    Ok(())
}
