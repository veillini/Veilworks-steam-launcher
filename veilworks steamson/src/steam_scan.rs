use std::{collections::{HashMap, HashSet}, env, fs, path::{Path, PathBuf}};

#[derive(Clone, Debug)]
pub struct InstalledGame { pub appid: u32, pub name: String }

// Read quoted key/value pairs from Valve KeyValues text. Handles escaped quotes/backslashes.
fn quoted_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '"' { continue; }
        let mut token = String::new();
        while let Some(c) = chars.next() {
            if c == '"' { break; }
            if c == '\\' {
                match chars.peek().copied() {
                    Some('"') | Some('\\') => { token.push(chars.next().unwrap()); }
                    _ => token.push(c),
                }
            } else { token.push(c); }
        }
        tokens.push(token);
    }
    tokens
}
fn kv_value(content: &str, wanted: &str) -> Option<String> {
    content.lines().filter_map(|line| {
        let tokens = quoted_tokens(line);
        if tokens.len() >= 2 && tokens[0].eq_ignore_ascii_case(wanted) { Some(tokens[1].clone()) } else { None }
    }).next()
}
fn steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(target_os = "windows") {
        for key in ["PROGRAMFILES(X86)", "PROGRAMFILES"] {
            if let Some(v) = env::var_os(key) { roots.push(PathBuf::from(v).join("Steam")); }
        }
        if let Some(v) = env::var_os("LOCALAPPDATA") { roots.push(PathBuf::from(v).join("Steam")); }
        // Optional override for custom installations.
    } else if let Some(home) = env::var_os("HOME") {
        let h = PathBuf::from(home);
        roots.extend([h.join(".local/share/Steam"), h.join(".steam/steam"), h.join(".steam/root"), h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam")]);
    }
    if let Some(v) = env::var_os("VEILWORKS_STEAM_PATH") { roots.push(PathBuf::from(v)); }
    roots
}
fn libraries(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.to_path_buf()];
    let file = root.join("steamapps/libraryfolders.vdf");
    if let Ok(text) = fs::read_to_string(file) {
        for line in text.lines() {
            let fields = quoted_tokens(line);
            if fields.len() < 2 { continue; }
            let key = fields[0].as_str();
            if key.eq_ignore_ascii_case("path") || key.chars().all(|c| c.is_ascii_digit()) {
                let candidate = PathBuf::from(&fields[1]);
                if candidate.join("steamapps").is_dir() { out.push(candidate); }
            }
        }
    }
    out
}
pub fn scan() -> Vec<InstalledGame> {
    let mut found = HashMap::<u32, String>::new();
    let mut visited = HashSet::new();
    for root in steam_roots() {
        if !root.join("steamapps").is_dir() { continue; }
        for library in libraries(&root) {
            let apps = library.join("steamapps");
            let canonical = fs::canonicalize(&apps).unwrap_or(apps.clone());
            if !visited.insert(canonical) { continue; }
            let Ok(entries) = fs::read_dir(apps) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(filename) = path.file_name().and_then(|n| n.to_str()) else { continue };
                if !filename.starts_with("appmanifest_") || !filename.ends_with(".acf") { continue; }
                let Ok(content) = fs::read_to_string(&path) else { continue };
                let Some(appid) = kv_value(&content, "appid").and_then(|s| s.parse::<u32>().ok()) else { continue };
                let name = kv_value(&content, "name").unwrap_or_else(|| format!("Steam App {appid}"));
                found.insert(appid, name);
            }
        }
    }
    let mut result: Vec<_> = found.into_iter().map(|(appid,name)| InstalledGame { appid, name }).collect();
    result.sort_by_key(|g| g.name.to_lowercase());
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_manifest() {
        let sample = "\"AppState\"\n{\n\"appid\" \"730\"\n\"name\" \"Counter-Strike 2\"\n}";
        assert_eq!(kv_value(sample,"appid").unwrap(), "730");
        assert_eq!(kv_value(sample,"name").unwrap(), "Counter-Strike 2");
    }
    #[test]
    fn handles_windows_path() {
        assert_eq!(quoted_tokens("\"path\" \"D:\\\\SteamLibrary\""), vec!["path", "D:\\SteamLibrary"]);
    }
}
