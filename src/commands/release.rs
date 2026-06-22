use crate::client::Client;
use anyhow::{anyhow, Result};
use std::io::{self, BufRead, Write};

pub async fn run(client: Client, instance_uuid: String, yes: bool) -> Result<()> {
    if !yes {
        print!("Release {}? This cannot be undone. [y/N] ", instance_uuid);
        io::stdout().flush()?;
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line)?;
        if !line.trim().eq_ignore_ascii_case("y") {
            return Err(anyhow!("aborted"));
        }
    }
    client.release(instance_uuid.clone()).await?;
    println!("Released {}", instance_uuid);
    Ok(())
}
