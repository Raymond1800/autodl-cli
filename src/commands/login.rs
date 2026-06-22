use crate::config;
use anyhow::Result;

pub fn run(token: String) -> Result<()> {
    let path = config::save_token(&token)?;
    println!("Token saved to {}", path.display());
    Ok(())
}
