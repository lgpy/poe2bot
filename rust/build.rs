//! The website is built by Node (`npm run build` in site/app) and embedded in the bot. This stops
//! a build from quietly shipping a missing or out-of-date page.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

const BUILT: [&str; 3] = ["index.html", "app.js", "app.css"];
/// What the page is built from, besides everything in site/app/src.
const INPUTS: [&str; 5] = ["index.html", "vite.config.ts", "svelte.config.js", "package.json", "package-lock.json"];
const FIX: &str = "Run `npm ci` and then `npm run build` in rust/site/app, then build again.";

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The newest source file under `dir`, leaving out tests, which aren't part of the page.
fn newest(dir: &Path, found: &mut Option<(SystemTime, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "test" {
                newest(&path, found);
            }
        } else if !name.ends_with(".test.ts") {
            keep(&path, found);
        }
    }
}

fn keep(path: &Path, found: &mut Option<(SystemTime, PathBuf)>) {
    if let Some(at) = modified(path)
        && found.as_ref().is_none_or(|(best, _)| at > *best)
    {
        *found = Some((at, path.to_path_buf()));
    }
}

fn main() {
    let app = Path::new("site/app");
    let dist = Path::new("site/dist");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=site/app/src");
    println!("cargo:rerun-if-changed=site/dist");
    for input in INPUTS {
        println!("cargo:rerun-if-changed=site/app/{input}");
    }

    let mut oldest_built: Option<SystemTime> = None;
    for name in BUILT {
        let Some(at) = modified(&dist.join(name)) else {
            panic!("\n\nThe website isn't built: rust/site/dist/{name} is missing.\n{FIX}\n\n");
        };
        oldest_built = Some(oldest_built.map_or(at, |old| old.min(at)));
    }

    let mut source = None;
    newest(&app.join("src"), &mut source);
    for input in INPUTS {
        keep(&app.join(input), &mut source);
    }
    if let (Some(built), Some((changed, path))) = (oldest_built, source)
        && changed > built
    {
        panic!(
            "\n\nThe website build is out of date: {} changed after it was built.\n{FIX}\n\n",
            path.display()
        );
    }
}
