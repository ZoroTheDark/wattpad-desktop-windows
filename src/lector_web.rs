use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReaderPrefs { pub font_size: u32, pub theme: String, pub font_family: String }

impl Default for ReaderPrefs {
    fn default() -> Self { Self { font_size: 16, theme: "theme-light".into(), font_family: "sans-serif".into() } }
}

fn reader_prefs_path() -> PathBuf { crate::paths::data_dir().join("reader_prefs.json") }

pub fn cargar_preferencias_lector(is_dark_mode: bool) -> ReaderPrefs {
    let path = reader_prefs_path();
    if let Ok(json) = fs::read_to_string(path) {
        if let Ok(prefs) = serde_json::from_str::<ReaderPrefs>(&json) { return normalizar_preferencias(prefs, is_dark_mode); }
    }
    let mut prefs = ReaderPrefs::default();
    if is_dark_mode { prefs.theme = "theme-dark".into(); }
    prefs
}

pub fn guardar_preferencias_lector(prefs: &ReaderPrefs) {
    let prefs = normalizar_preferencias(prefs.clone(), false);
    let path = reader_prefs_path();
    if let Some(parent) = path.parent() { if let Err(err) = fs::create_dir_all(parent) { eprintln!("No se pudo crear el directorio de preferencias: {err}"); return; } }
    match serde_json::to_vec_pretty(&prefs) {
        Ok(json) => if let Err(err) = fs::write(path, json) { eprintln!("No se pudieron guardar las preferencias: {err}"); },
        Err(err) => eprintln!("No se pudieron serializar las preferencias: {err}"),
    }
}

fn normalizar_preferencias(mut prefs: ReaderPrefs, is_dark: bool) -> ReaderPrefs {
    prefs.font_size = prefs.font_size.clamp(12, 36);
    if !matches!(prefs.theme.as_str(), "theme-light" | "theme-sepia" | "theme-dark") { prefs.theme = if is_dark { "theme-dark" } else { "theme-light" }.into(); }
    if !matches!(prefs.font_family.as_str(), "sans-serif" | "serif" | "monospace") { prefs.font_family = "sans-serif".into(); }
    prefs
}
