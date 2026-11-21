use poe2bot::config;

fn main() {
    match config::load_config() {
        Ok(cfg) => println!("Config loaded: guild {}, db {}", cfg.guild_id, cfg.db_path),
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(1);
        }
    }
}
