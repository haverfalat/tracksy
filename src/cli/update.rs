use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::process::Command;

const REPO: &str = "haverfalat/tracksy";
const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(serde::Deserialize)]
struct LatestRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
}

fn asset_name() -> Result<&'static str, Box<dyn std::error::Error + Send + Sync>> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("tracksy-windows-x86_64.zip"),
        ("macos", "aarch64") => Ok("tracksy-macos-arm64.tar.gz"),
        ("macos", "x86_64") => Ok("tracksy-macos-x86_64.tar.gz"),
        ("linux", "x86_64") => Ok("tracksy-linux-x86_64.tar.gz"),
        (os, arch) => Err(format!("no prebuilt release archive for {os}/{arch}").into()),
    }
}

fn normalize_version(tag: &str) -> &str {
    tag.trim().trim_start_matches(['v', 'V'])
}

fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let core = normalize_version(version).split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => normalize_version(latest) != normalize_version(current),
    }
}

pub async fn run(
    check: bool,
    force: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let http = reqwest::Client::builder()
        .user_agent(format!("tracksy/{CURRENT}"))
        .timeout(Duration::from_secs(30))
        .build()?;
    let release: LatestRelease = http
        .get(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let latest = normalize_version(&release.tag_name);
    let newer = is_newer(latest, CURRENT);
    if !newer && !force {
        println!("tracksy v{CURRENT} is already up to date.");
        return Ok(());
    }
    if check {
        if newer {
            println!("Update available: v{CURRENT} -> v{latest}");
            if !release.html_url.is_empty() {
                println!("Release: {}", release.html_url);
            }
            println!("Run `tracksy update` to install.");
        } else {
            println!("tracksy v{CURRENT} is up to date.");
        }
        return Ok(());
    }

    let asset = asset_name()?;
    let url = format!(
        "https://github.com/{REPO}/releases/download/{}/{asset}",
        release.tag_name
    );
    println!("Downloading tracksy v{latest} ({asset})...");
    let bytes = http
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    let temp = tempfile::tempdir()?;
    let archive = temp.path().join(asset);
    tokio::fs::write(&archive, &bytes).await?;

    let extracted = extract(&archive, temp.path()).await?;
    let current_exe = std::env::current_exe()?;
    replace_executable(&extracted, &current_exe)?;

    println!(
        "Updated tracksy: v{CURRENT} -> v{latest} ({})",
        current_exe.display()
    );
    Ok(())
}

async fn extract(
    archive: &Path,
    dest: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    let bin_name = if cfg!(windows) {
        "tracksy.exe"
    } else {
        "tracksy"
    };
    let status = if archive.extension().is_some_and(|e| e == "zip") {
        Command::new("tar")
            .arg("-xf")
            .arg(archive)
            .arg("-C")
            .arg(dest)
            .status()
            .await?
    } else {
        Command::new("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(dest)
            .status()
            .await?
    };
    if !status.success() {
        return Err(format!("failed to extract {}", archive.display()).into());
    }
    let binary = dest.join(bin_name);
    if !binary.is_file() {
        return Err(format!("archive did not contain {bin_name}").into());
    }
    Ok(binary)
}

fn replace_executable(
    new_binary: &Path,
    target: &Path,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new_binary, std::fs::Permissions::from_mode(0o755))?;
        let staged = target.with_extension("new");
        std::fs::copy(new_binary, &staged)?;
        std::fs::rename(&staged, target)?;
    }
    #[cfg(windows)]
    {
        let backup = target.with_extension("exe.old");
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(target, &backup)?;
        if let Err(err) = std::fs::copy(new_binary, target) {
            let _ = std::fs::rename(&backup, target);
            return Err(err.into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_tags() {
        assert!(is_newer("v0.1.10", "0.1.9"));
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(!is_newer("v0.1.9", "0.1.9"));
        assert!(!is_newer("v0.1.8", "0.1.9"));
    }
}
