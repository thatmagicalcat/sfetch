use config::{Config, ConfigError, File};
use crossterm::style::Color;
use serde::Deserialize;

const CFG_FILE_NAME: &str = "config.toml";

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub image_width: u32,
    pub padding: u32,
    pub track_color: String,
    pub type_color: String,
    pub artists_color: String,
    pub album_color: String,
    pub popularity_color: String,
    pub duration_color: String,
    pub explicit_color: String,
    pub order: Vec<String>,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let mut builder = Config::builder()
            .set_default("image_width", 30)?
            .set_default("padding", 4)?
            .set_default("track_color", "green")?
            .set_default("type_color", "dark_yellow")?
            .set_default("artists_color", "blue")?
            .set_default("album_color", "magenta")?
            .set_default("popularity_color", "cyan")?
            .set_default("duration_color", "yellow")?
            .set_default("explicit_color", "red")?
            .set_default(
                "order",
                vec![
                    "Track",
                    "Type",
                    "Artists",
                    "Album",
                    "Popularity",
                    "Duration",
                    "Explicit",
                ],
            )?;

        if let Some(home_dir) = std::env::home_dir() {
            let config_path = home_dir.join(".config").join("sfetch").join(CFG_FILE_NAME);
            builder = builder.add_source(File::from(config_path).required(false));
        }

        builder = builder
            .add_source(File::with_name(CFG_FILE_NAME).required(false))
            .add_source(config::Environment::with_prefix("MUSIC_FETCH"));

        let config = builder.build()?;
        config.try_deserialize()
    }
}

pub fn parse_color(c: &str) -> Color {
    match c.to_lowercase().as_str() {
        "black" => Color::Black,
        "dark_grey" => Color::DarkGrey,
        "red" => Color::Red,
        "dark_red" => Color::DarkRed,
        "green" => Color::Green,
        "dark_green" => Color::DarkGreen,
        "yellow" => Color::Yellow,
        "dark_yellow" => Color::DarkYellow,
        "blue" => Color::Blue,
        "dark_blue" => Color::DarkBlue,
        "magenta" => Color::Magenta,
        "dark_magenta" => Color::DarkMagenta,
        "cyan" => Color::Cyan,
        "dark_cyan" => Color::DarkCyan,
        "white" => Color::White,
        "grey" => Color::Grey,
        _ => Color::White,
    }
}
