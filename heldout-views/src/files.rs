//! Finding the game file, saved games and settings on disk.
use doom_core::fatal;
use doom_core::game::Storage;
use std::path::{Path, PathBuf};

const NAMES: [&str; 11] = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];

fn folders() -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from(".")];
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        v.push(d);
    }
    v.extend(std::env::var_os("DOOMWADDIR").map(PathBuf::from));
    if let Some(p) = std::env::var_os("DOOMWADPATH") {
        v.extend(std::env::split_paths(&p));
    }
    if let Some(h) = std::env::var_os("HOME") {
        v.push(Path::new(&h).join(".local/share/games/doom"));
    }
    v.extend(["/usr/local/share/games/doom", "/usr/share/games/doom", "/usr/local/share/doom", "/usr/share/doom"].map(PathBuf::from));
    v
}
pub fn find_game(name: Option<&str>) -> PathBuf {
    if let Some(n) = name {
        if Path::new(n).is_file() {
            return n.into();
        }
        return folders().into_iter().map(|f| f.join(n)).find(|p| p.is_file()).unwrap_or_else(|| fatal(format!("game file {n} not found")));
    }
    folders().iter().flat_map(|f| NAMES.iter().map(move |n| f.join(n))).find(|p| p.is_file()).unwrap_or_else(|| fatal("no game file found; name one with -iwad"))
}
pub fn read(path: &Path) -> Vec<u8> { std::fs::read(path).unwrap_or_else(|e| fatal(format!("{}: {e}", path.display()))) }

/// Saved games in one folder; everything else by its own path.
pub struct Disk { pub saves: PathBuf, pub game: PathBuf }
impl Storage for Disk {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        if name.ends_with(".deh") {
            let next = self.game.parent().map(|p| p.join(name));
            return next.into_iter().chain(folders().into_iter().map(|f| f.join(name))).find_map(|p| std::fs::read(p).ok());
        }
        std::fs::read(self.saves.join(name)).ok()
    }
    fn write(&mut self, name: &str, data: &[u8]) {
        let p = if name.ends_with(".dsg") { self.saves.join(name) } else { name.into() };
        // the old file stays if writing fails
        let tmp = p.with_extension("tmp");
        if let Err(e) = std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, &p)) {
            eprintln!("{}: {e}", p.display());
        }
    }
}
pub fn settings_path(arg: Option<&str>) -> PathBuf {
    if let Some(a) = arg {
        return a.into();
    }
    let dir = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or(std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")));
    dir.unwrap_or_default().join("doom-rs").join("default.cfg")
}
