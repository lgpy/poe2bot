//! Load bot settings from the environment / .env file.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub token: String,
    pub guild_id: u64,
    pub db_path: String,
}

/// Pure config parser: `get` looks up a variable by name.
pub fn parse_config<F>(get: F) -> Result<Config, String>
where
    F: Fn(&str) -> Option<String>,
{
    let require = |name: &str| -> Result<String, String> {
        let value = get(name).unwrap_or_default().trim().to_string();
        if value.is_empty() {
            Err(format!(
                "Missing {name}. Copy .env.example to .env and fill in {name}."
            ))
        } else {
            Ok(value)
        }
    };
    let token = require("DISCORD_TOKEN")?;
    let guild_raw = require("GUILD_ID")?;
    let guild_id = guild_raw
        .parse::<u64>()
        .map_err(|_| "GUILD_ID must be a number (your Discord server id).".to_string())?;
    let db_path = get("DB_PATH").unwrap_or_default().trim().to_string();
    let db_path = if db_path.is_empty() {
        "poe2bot.db".to_string()
    } else {
        db_path
    };
    Ok(Config {
        token,
        guild_id,
        db_path,
    })
}

/// Load `.env` (if present), then parse the process environment.
pub fn load_config() -> Result<Config, String> {
    let _ = dotenvy::dotenv();
    parse_config(|name| std::env::var(name).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(pairs: &[(&str, &str)]) -> Result<Config, String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        parse_config(|name| map.get(name).cloned())
    }

    #[test]
    fn missing_token() {
        assert_eq!(
            cfg(&[("GUILD_ID", "1")]),
            Err(
                "Missing DISCORD_TOKEN. Copy .env.example to .env and fill in DISCORD_TOKEN."
                    .to_string()
            )
        );
    }

    #[test]
    fn blank_token_counts_as_missing() {
        assert_eq!(
            cfg(&[("DISCORD_TOKEN", "   "), ("GUILD_ID", "1")]),
            Err(
                "Missing DISCORD_TOKEN. Copy .env.example to .env and fill in DISCORD_TOKEN."
                    .to_string()
            )
        );
    }

    #[test]
    fn missing_guild() {
        assert_eq!(
            cfg(&[("DISCORD_TOKEN", "t")]),
            Err("Missing GUILD_ID. Copy .env.example to .env and fill in GUILD_ID.".to_string())
        );
    }

    #[test]
    fn non_numeric_guild() {
        assert_eq!(
            cfg(&[("DISCORD_TOKEN", "t"), ("GUILD_ID", "abc")]),
            Err("GUILD_ID must be a number (your Discord server id).".to_string())
        );
    }

    #[test]
    fn defaults_db_path_and_trims() {
        let c = cfg(&[("DISCORD_TOKEN", " tok "), ("GUILD_ID", " 42 ")]).unwrap();
        assert_eq!(
            c,
            Config {
                token: "tok".into(),
                guild_id: 42,
                db_path: "poe2bot.db".into()
            }
        );
    }

    #[test]
    fn custom_db_path() {
        let c = cfg(&[
            ("DISCORD_TOKEN", "t"),
            ("GUILD_ID", "1"),
            ("DB_PATH", " x.db "),
        ])
        .unwrap();
        assert_eq!(c.db_path, "x.db");
        let c = cfg(&[("DISCORD_TOKEN", "t"), ("GUILD_ID", "1"), ("DB_PATH", "  ")]).unwrap();
        assert_eq!(c.db_path, "poe2bot.db");
    }
}
