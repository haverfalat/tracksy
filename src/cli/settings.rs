use super::{Result, args::ConfigAction};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tracksy::{ClientConfig, Tracksy};

/// Returns the settings file path and whether a missing file is acceptable.
fn resolve_path(explicit: Option<&Path>) -> Result<(PathBuf, bool)> {
    if let Some(file) = explicit {
        return Ok((file.to_owned(), false));
    }
    if let Some(file) = std::env::var_os("TRACKSY_CONFIG").filter(|p| !p.is_empty()) {
        return Ok((file.into(), false));
    }
    let path = dirs::config_dir()
        .ok_or("cannot locate user configuration directory; use --config")?
        .join("tracksy")
        .join("config.json");
    Ok((path, true))
}

fn read(file: &Path, optional: bool) -> Result<Value> {
    match fs::read(file) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", file.display()).into())
        }
        Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(format!("{}: {e}", file.display()).into()),
    }
}

fn parse(value: &Value) -> Result<ClientConfig> {
    if value.pointer("/lyrics/spicyLyrics").is_some()
        || value.pointer("/lyrics/spicy_lyrics").is_some()
    {
        return Err(
            "keep developer keys out of CLI config; set SPICY_LYRICS_SECRET_KEY instead".into(),
        );
    }
    let mut config = ClientConfig::deserialize(value)?;
    if value.pointer("/download/directory").is_none() {
        config.download.directory = ".".into();
    }
    config.validate()?;
    Ok(config)
}

pub fn load(explicit: Option<&Path>) -> Result<ClientConfig> {
    let (file, optional) = resolve_path(explicit)?;
    let data = read(&file, optional)?;
    parse(&data).map_err(|e| format!("{}: {e}", file.display()).into())
}

fn change(data: &mut Value, key: &str, value: Option<Value>) -> Result {
    let mut keys = key.split('.').peekable();
    let mut current = data;
    while let Some(k) = keys.next() {
        if k.is_empty() {
            return Err("empty configuration key".into());
        }
        let object = current
            .as_object_mut()
            .ok_or("expected an object in configuration path")?;
        if keys.peek().is_none() {
            if let Some(v) = value {
                object.insert(k.into(), v);
            } else if object.remove(k).is_none() {
                return Err(format!("setting {key} is not set").into());
            }
            return Ok(());
        }
        current = object.entry(k).or_insert_with(|| json!({}));
    }
    Ok(())
}

pub fn run(action: &ConfigAction, explicit: Option<&Path>) -> Result {
    let (file, _) = resolve_path(explicit)?;
    if matches!(action, ConfigAction::Path) {
        println!("{}", file.display());
        return Ok(());
    }
    let init = matches!(action, ConfigAction::Init { .. });
    if init && file.exists() {
        return Err(format!("{} already exists; use config set", file.display()).into());
    }
    let mut data = match action {
        ConfigAction::Init { spicy_lyrics } => {
            let mut starter = json!({"country":"US","download":{"directory":".","format":"mp3"},"lyrics":{"embed":true,"saveLrc":false}});
            if *spicy_lyrics {
                let mut order = tracksy::lyrics::DEFAULT_PROVIDERS.to_vec();
                order.insert(0, tracksy::lyrics::LyricsProvider::SpicyLyrics);
                starter["lyrics"]["providers"] = json!(order);
            }
            starter
        }
        _ => read(&file, matches!(action, ConfigAction::Set { .. }))?,
    };
    match action {
        ConfigAction::Set { key, value } => {
            let value = if key.ends_with("providers") || key == "sources" {
                if value.starts_with('[') {
                    serde_json::from_str(value)?
                } else {
                    json!(value.split(',').map(str::trim).collect::<Vec<_>>())
                }
            } else {
                serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.clone()))
            };
            change(&mut data, key, Some(value))?;
        }
        ConfigAction::Unset { key } => change(&mut data, key, None)?,
        _ => {}
    }
    let config = parse(&data)?;
    Tracksy::from_config(config)?;
    match action {
        ConfigAction::Show => {
            println!("{}", serde_json::to_string_pretty(&data)?);
            return Ok(());
        }
        ConfigAction::Check => {
            println!("Valid settings    {}", file.display());
            let present =
                std::env::var("SPICY_LYRICS_SECRET_KEY").is_ok_and(|s| !s.trim().is_empty());
            println!(
                "Spicy Lyrics key  {}",
                if present {
                    "present (unverified)"
                } else {
                    "not set"
                }
            );
            return Ok(());
        }
        _ => {}
    }
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut tmp, &data)?;
    writeln!(tmp)?;
    tmp.as_file().sync_all()?;
    if init {
        tmp.persist_noclobber(&file)?;
    } else {
        tmp.persist(&file)?;
    }
    println!("Saved {}", file.display());
    Ok(())
}
