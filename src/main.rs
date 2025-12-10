use std::io::stdout;

mod config;
use config::Settings;

use dotenvy::dotenv;
use rspotify::{
    AuthCodeSpotify, Credentials, OAuth,
    model::{CurrentlyPlayingContext, FullTrack},
    prelude::*,
    scopes,
};

use crossterm::{
    cursor::{MoveDown, MoveToColumn, MoveToRow, MoveUp},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    _ = dotenv();
    let settings = Settings::new()?;

    let mut stdout = stdout();
    let FullTrack {
        album,
        artists,
        duration,
        explicit,
        name: track,
        id,
        popularity,
        r#type,
        ..
    } = fetch_track().await?;

    execute! {
        stdout,
        Clear(ClearType::All),
        crossterm::cursor::MoveTo(0, 0)
    }?;

    let conf = viuer::Config {
        width: Some(settings.image_width),
        transparent: true,
        ..Default::default()
    };

    let padding = settings.padding as u16;
    let mut start_col = padding;
    let mut current_row_offset = 1;
    let mut print_height = u32::MAX;
    let mut album_cover_url = None;

    if let Some(img) = album.images.first() {
        album_cover_url = Some(img.url.clone());

        let img_bytes = reqwest::get(&img.url).await?.bytes().await?;
        let img = image::load_from_memory(&img_bytes)?;
        let (actual_w, actual_h) = viuer::print(&img, &conf)?;

        queue! {
            stdout,
            MoveUp(actual_h as u16)
        }?;

        print_height = actual_h;
        start_col += actual_w as u16;
    };

    let mut print_line = |key: &str, value: &str, color: Color| {
        if current_row_offset < print_height {
            queue! {
                stdout,
                MoveToColumn(start_col as _),
                MoveToRow(current_row_offset as _),
                SetForegroundColor(color),
                Print(format!("{:<12}", key)),
                ResetColor,
                Print(value),
            }
            .unwrap();
            current_row_offset += 1;
        }
    };

    let artists = artists
        .into_iter()
        .map(|i| i.name)
        .collect::<Vec<_>>()
        .join(", ");

    for field in &settings.order {
        match field.as_str() {
            "Track" => print_line("Track", &track, config::parse_color(&settings.track_color)),
            "Type" => print_line(
                "Type",
                &r#type.to_string(),
                config::parse_color(&settings.type_color),
            ),
            "Artists" => print_line("Artists", &artists, config::parse_color(&settings.artists_color)),
            "Album" => print_line("Album", &album.name, config::parse_color(&settings.album_color)),
            "Popularity" => print_line(
                "Popularity",
                &format!("{popularity}%"),
                config::parse_color(&settings.popularity_color),
            ),
            "Duration" => print_line(
                "Duration",
                &format_time(duration),
                config::parse_color(&settings.duration_color),
            ),
            "Explicit" => print_line(
                "Explicit",
                if explicit { "Yes" } else { "No" },
                config::parse_color(&settings.explicit_color),
            ),
            _ => (),
        }
    }

    if let Some(id) = id {
        let track_link = make_hyperlink("link", &id.url());
        current_row_offset += 1;

        queue! {
            stdout,
            MoveToColumn(start_col as _),
            MoveToRow(current_row_offset as _),
            SetForegroundColor(Color::Blue),
            Print(track_link),
        }?;
    }

    if let Some(album_cover_url) = album_cover_url {
        let album_cover = make_hyperlink("album cover", &album_cover_url);

        queue! {
            stdout,
            MoveToRow(current_row_offset as _),
            ResetColor,
            Print(" · "),
            SetForegroundColor(Color::Blue),
            Print(album_cover),
        }?;
    }

    let remaining_lines = print_height.saturating_sub(current_row_offset);
    if remaining_lines > 0 {
        queue! { stdout, MoveDown(remaining_lines as u16) }?;
    }

    execute! { stdout, MoveDown(1), MoveToColumn(0) }?;

    Ok(())
}

fn format_time(t: chrono::Duration) -> String {
    let secs = t.num_seconds();
    let minutes = secs / 60;
    let rem_secs = secs % 60;

    format!("{minutes:02}:{rem_secs:02}")
}

fn make_hyperlink(text: &str, url: &str) -> String {
    format!("\x1b]8;;{}\x1b\\{}\x1b]8;;\x1b\\", url, text)
}

async fn fetch_track() -> Result<FullTrack, Box<dyn std::error::Error>> {
    let creds = Credentials::from_env().ok_or("cannot load creds from env")?;
    let scopes = scopes! {
        "user-read-currently-playing"
    };

    let oauth = OAuth::from_env(scopes).unwrap();
    let spotify = AuthCodeSpotify::with_config(
        creds,
        oauth,
        rspotify::Config {
            cache_path: std::env::home_dir()
                .unwrap()
                .join(".cache")
                .join(".spotify_token_cache.json"),
            token_cached: true,
            ..Default::default()
        },
    );

    let url = spotify.get_authorize_url(false)?;
    spotify.prompt_for_token(&url).await?;

    match spotify.current_playing(None, None::<Vec<_>>).await {
        Ok(Some(CurrentlyPlayingContext {
            item: Some(rspotify::model::PlayableItem::Track(track)),
            ..
        })) => Ok(track),

        Ok(Some(_)) | Ok(None) => {
            println!(
                "Nothing is currently playing or probably it is not a standard track (like a podcast?)"
            );
            std::process::exit(0);
        }

        Err(e) => {
            eprintln!("Error fetching data: {:?}", e);
            std::process::exit(0);
        }
    }
}
