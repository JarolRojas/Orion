use gtk4::CssProvider;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ThemeLoader {
    provider: CssProvider,
    directory: PathBuf,
}

impl ThemeLoader {
    pub fn new() -> Result<Self, String> {
        let loader = Self {
            provider: CssProvider::new(),
            directory: styles_directory(),
        };
        loader.reload()?;
        Ok(loader)
    }

    pub fn provider(&self) -> &CssProvider {
        &self.provider
    }

    pub fn reload(&self) -> Result<(), String> {
        let tokens = read_stylesheet(&self.directory, "tokens.css")?;
        let osd = read_stylesheet(&self.directory, "osd.css")?;
        let window_menu = read_stylesheet(&self.directory, "window_menu.css")?;
        let expose = read_stylesheet(&self.directory, "expose.css")?;
        self.provider
            .load_from_string(&format!("{tokens}\n{osd}\n{window_menu}\n{expose}"));
        Ok(())
    }
}

fn read_stylesheet(directory: &Path, filename: &str) -> Result<String, String> {
    let path = directory.join(filename);
    fs::read_to_string(&path).map_err(|error| format!("Could not read {}: {error}", path.display()))
}

fn styles_directory() -> PathBuf {
    let user_directory = env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .map(|home| home.join(".local/share/orion/assets/styles"));
    if let Some(directory) = user_directory {
        if directory.join("tokens.css").is_file()
            && directory.join("osd.css").is_file()
            && directory.join("window_menu.css").is_file()
            && directory.join("expose.css").is_file()
        {
            return directory;
        }
    }
    PathBuf::from("./assets/styles")
}
