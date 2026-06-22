// Token resolution (flag > env > config file). Not wired into main yet; the
// allow keeps the binary build/clippy clean until the login/command flow lands.
#![allow(dead_code)]

use anyhow::{anyhow, Result};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ResolvedToken {
    pub value: String,
    pub source: TokenSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenSource {
    Flag,
    Env,
    ConfigFile,
}

pub fn resolve(flag: Option<&str>) -> Result<ResolvedToken> {
    if let Some(v) = flag {
        return Ok(ResolvedToken {
            value: v.to_string(),
            source: TokenSource::Flag,
        });
    }
    if let Ok(v) = std::env::var("AUTODL_TOKEN") {
        return Ok(ResolvedToken {
            value: v,
            source: TokenSource::Env,
        });
    }
    let path = config_path()?;
    if path.exists() {
        let text = std::fs::read_to_string(&path)?;
        if let Some(v) = find_token_in_text(&text) {
            return Ok(ResolvedToken {
                value: v,
                source: TokenSource::ConfigFile,
            });
        }
        return Err(anyhow!(
            "config file {} exists but has no `token` key",
            path.display()
        ));
    }
    Err(anyhow!(
        "no token found. Run `autodl_cli login <token>` or set AUTODL_TOKEN"
    ))
}

/// Parse a `token = "..."` line out of the config file body. Returns `None`
/// if no non-empty token key is present. Extracted from `resolve()` so it can
/// be unit-tested in isolation (env/XDG manipulation in parallel tests is racy).
fn find_token_in_text(text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("token") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                let v = rest.trim().trim_matches('"').to_string();
                if !v.is_empty() {
                    return Some(v);
                }
            }
        }
    }
    None
}

pub fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir().ok_or_else(|| anyhow!("cannot find config dir"))?;
    Ok(dir.join("autodl_cli").join("config.toml"))
}

pub fn save_token(token: &str) -> Result<PathBuf> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = format!("token = \"{}\"\n", token);
    std::fs::write(&path, body)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_token_from_config_file() {
        let cases: &[(&str, Option<&str>)] = &[
            ("token = \"abc\"\n", Some("abc")),
            ("# comment\ntoken = \"xyz\"\n", Some("xyz")),
            ("other = \"x\"\n", None),
            ("token = \"\"\n", None),
        ];
        for (input, expected) in cases {
            let got = find_token_in_text(input);
            match expected {
                Some(want) => assert_eq!(got.as_deref(), Some(*want), "input: {input:?}"),
                None => assert!(got.is_none(), "input: {input:?}"),
            }
        }
    }
}
