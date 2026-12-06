use std::path::PathBuf;

const APP_DIR: &str = "mi-cliente-wattpad";

/// Devuelve el directorio persistente de datos de la aplicación y procura crearlo.
pub fn data_dir() -> PathBuf {
    let base = platform_data_dir();
    if let Err(error) = std::fs::create_dir_all(&base) {
        eprintln!(
            "No se pudo crear el directorio de datos {}: {error}",
            base.display()
        );
    }
    base
}

fn platform_data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
    base.join(APP_DIR)
}
