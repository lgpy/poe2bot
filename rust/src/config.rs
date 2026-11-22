//! Load bot settings from the environment / .env file.

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub token: String,
    pub guild_id: u64,
    pub db_path: String,
    /// Folder the static website is written to (`SITE_DIR`, default "site").
    pub site_dir: String,
    /// Scratch folder wrangler runs in when publishing the site (next to `.env`).
    pub wrangler_dir: String,
    /// Folder of the `.env` file that was loaded, if any.
    pub env_dir: Option<std::path::PathBuf>,
}

/// Default website folder, next to the `.env` file.
pub const DEFAULT_SITE_DIR: &str = "site";
/// Scratch folder for `wrangler pages deploy`, next to the `.env` file.
pub const WRANGLER_DIR: &str = ".wrangler-work";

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
    let site_dir = get("SITE_DIR").unwrap_or_default().trim().to_string();
    let site_dir = if site_dir.is_empty() {
        DEFAULT_SITE_DIR.to_string()
    } else {
        site_dir
    };
    Ok(Config {
        token,
        guild_id,
        db_path,
        site_dir,
        wrangler_dir: WRANGLER_DIR.to_string(),
        env_dir: None,
    })
}

/// A relative `db_path` is placed next to the `.env` file that was loaded; an absolute path, or
/// no `.env` at all, leaves it unchanged (relative to the working directory).
pub fn resolve_db_path(db_path: &str, env_dir: Option<&Path>) -> String {
    match env_dir {
        Some(dir) if Path::new(db_path).is_relative() => {
            dir.join(db_path).to_string_lossy().into_owned()
        }
        _ => db_path.to_string(),
    }
}

/// Load `.env` (if present, searching parent folders), then parse the process environment.
/// A relative `DB_PATH` / `SITE_DIR` is resolved against the folder holding the `.env` that was
/// found.
pub fn load_config() -> Result<Config, String> {
    let env_file = dotenvy::dotenv().ok();
    let mut cfg = parse_config(|name| std::env::var(name).ok())?;
    resolve_paths(&mut cfg, env_file.as_deref().and_then(Path::parent));
    Ok(cfg)
}

/// Resolve the relative paths in `cfg` (database file, website folder, wrangler scratch folder)
/// against the `.env` folder.
pub fn resolve_paths(cfg: &mut Config, env_dir: Option<&Path>) {
    cfg.db_path = resolve_db_path(&cfg.db_path, env_dir);
    cfg.site_dir = resolve_db_path(&cfg.site_dir, env_dir);
    cfg.wrangler_dir = resolve_db_path(&cfg.wrangler_dir, env_dir);
    cfg.env_dir = env_dir.map(Path::to_path_buf);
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
                db_path: "poe2bot.db".into(),
                site_dir: "site".into(),
                wrangler_dir: ".wrangler-work".into(),
                env_dir: None,
            }
        );
    }

    #[test]
    fn wrangler_dir_sits_next_to_env() {
        let mut c = cfg(&[("DISCORD_TOKEN", "t"), ("GUILD_ID", "1")]).unwrap();
        let dir = Path::new("envdir");
        resolve_paths(&mut c, Some(dir));
        assert_eq!(c.wrangler_dir, dir.join(".wrangler-work").to_string_lossy());
        assert_eq!(c.env_dir.as_deref(), Some(dir));
    }

    #[test]
    fn site_dir_default_custom_and_resolved_like_db_path() {
        let c = cfg(&[
            ("DISCORD_TOKEN", "t"),
            ("GUILD_ID", "1"),
            ("SITE_DIR", "  "),
        ])
        .unwrap();
        assert_eq!(c.site_dir, "site");
        let c = cfg(&[
            ("DISCORD_TOKEN", "t"),
            ("GUILD_ID", "1"),
            ("SITE_DIR", " public/board "),
        ])
        .unwrap();
        assert_eq!(c.site_dir, "public/board");
        // same rule as DB_PATH: relative -> next to .env, absolute or no .env -> unchanged
        let dir = Path::new("envdir");
        let mut d = cfg(&[("DISCORD_TOKEN", "t"), ("GUILD_ID", "1")]).unwrap();
        resolve_paths(&mut d, Some(dir));
        assert_eq!(d.site_dir, dir.join("site").to_string_lossy());
        assert_eq!(d.db_path, dir.join("poe2bot.db").to_string_lossy());
        let mut d = cfg(&[("DISCORD_TOKEN", "t"), ("GUILD_ID", "1")]).unwrap();
        resolve_paths(&mut d, None);
        assert_eq!(d.site_dir, "site");
        let abs = std::env::temp_dir().join("board");
        let abs = abs.to_string_lossy().into_owned();
        let mut d = cfg(&[
            ("DISCORD_TOKEN", "t"),
            ("GUILD_ID", "1"),
            ("SITE_DIR", &abs),
        ])
        .unwrap();
        resolve_paths(&mut d, Some(dir));
        assert_eq!(d.site_dir, abs);
    }

    #[test]
    fn db_path_resolves_against_env_dir() {
        let dir = Path::new("envdir");
        assert_eq!(
            resolve_db_path("poe2bot.db", Some(dir)),
            dir.join("poe2bot.db").to_string_lossy()
        );
        // no .env found -> stays relative to the working directory
        assert_eq!(resolve_db_path("poe2bot.db", None), "poe2bot.db");
        // absolute paths are left alone
        let abs = std::env::temp_dir().join("x.db");
        let abs = abs.to_string_lossy().into_owned();
        assert_eq!(resolve_db_path(&abs, Some(dir)), abs);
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
