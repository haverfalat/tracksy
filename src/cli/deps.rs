use super::{Result, ui::Ui};
use std::io::{self, IsTerminal, Write};
use std::process::{Command, Stdio};

#[derive(Clone, Copy)]
struct Tool {
    name: &'static str,
    winget_id: &'static str,
    brew_pkg: &'static str,
    apt_pkg: &'static str,
    pacman_pkg: &'static str,
    dnf_pkg: &'static str,
}

const YT_DLP: Tool = Tool {
    name: "yt-dlp",
    winget_id: "yt-dlp.yt-dlp",
    brew_pkg: "yt-dlp",
    apt_pkg: "yt-dlp",
    pacman_pkg: "yt-dlp",
    dnf_pkg: "yt-dlp",
};

const FFMPEG: Tool = Tool {
    name: "ffmpeg",
    winget_id: "Gyan.FFmpeg",
    brew_pkg: "ffmpeg",
    apt_pkg: "ffmpeg",
    pacman_pkg: "ffmpeg",
    dnf_pkg: "ffmpeg",
};

fn command_exists(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

fn check_tool(custom_path: Option<&str>, tool: Tool) -> bool {
    match custom_path {
        Some(path) => command_exists(path),
        None => command_exists(tool.name),
    }
}

pub fn ensure(yt_dlp: Option<&str>, ui: &Ui) -> Result {
    let mut missing = Vec::new();
    if !check_tool(yt_dlp, YT_DLP) {
        missing.push(YT_DLP);
    }
    if !command_exists(FFMPEG.name) {
        missing.push(FFMPEG);
    }
    if missing.is_empty() {
        return Ok(());
    }

    let names: Vec<_> = missing.iter().map(|t| t.name).collect();
    ui.say("MISSING", names.join(", "));

    let Some((manager, commands)) = install_plan(&missing) else {
        return Err(format!(
            "missing required tool(s): {}. Install them and make sure they are on PATH.",
            names.join(", ")
        )
        .into());
    };

    if !io::stdin().is_terminal() || ui.hidden {
        let hint = commands
            .iter()
            .map(|cmd| cmd.join(" "))
            .collect::<Vec<_>>()
            .join(" && ");
        return Err(format!(
            "missing required tool(s): {}. Install with: {hint}",
            names.join(", ")
        )
        .into());
    }

    print!("Install {} with {manager}? [Y/n] ", names.join(", "));
    let _ = io::stdout().flush();
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    let answer = answer.trim().to_ascii_lowercase();
    if !answer.is_empty() && answer != "y" && answer != "yes" {
        return Err(format!("missing required tool(s): {}", names.join(", ")).into());
    }

    for cmd in &commands {
        let Some((program, args)) = cmd.split_first() else {
            continue;
        };
        ui.say("INSTALL", cmd.join(" "));
        let status = Command::new(program).args(args).status()?;
        if !status.success() {
            return Err(format!("installer failed: {}", cmd.join(" ")).into());
        }
    }

    let still_missing: Vec<_> = missing
        .iter()
        .filter(|t| !command_exists(t.name))
        .map(|t| t.name)
        .collect();
    if !still_missing.is_empty() {
        return Err(format!(
            "installed {}, but it is not yet on PATH in this terminal. Restart your terminal and run tracksy again.",
            still_missing.join(", ")
        )
        .into());
    }
    Ok(())
}

fn batch_cmd(prefix: &[&'static str], pkgs: impl Iterator<Item = &'static str>) -> Vec<Vec<&'static str>> {
    let mut args = prefix.to_vec();
    args.extend(pkgs);
    vec![args]
}

fn install_plan(missing: &[Tool]) -> Option<(&'static str, Vec<Vec<&'static str>>)> {
    if cfg!(target_os = "windows") {
        if command_exists("winget") {
            let cmds = missing
                .iter()
                .map(|t| vec!["winget", "install", "-e", "--id", t.winget_id])
                .collect();
            return Some(("winget", cmds));
        }
        if command_exists("scoop") {
            return Some(("scoop", batch_cmd(&["scoop", "install"], missing.iter().map(|t| t.name))));
        }
        if command_exists("choco") {
            return Some(("choco", batch_cmd(&["choco", "install", "-y"], missing.iter().map(|t| t.name))));
        }
        return None;
    }

    if cfg!(target_os = "macos") {
        if command_exists("brew") {
            return Some(("Homebrew", batch_cmd(&["brew", "install"], missing.iter().map(|t| t.brew_pkg))));
        }
        return None;
    }

    if command_exists("apt-get") {
        return Some(("apt", batch_cmd(&["sudo", "apt-get", "install", "-y"], missing.iter().map(|t| t.apt_pkg))));
    }
    if command_exists("pacman") {
        return Some(("pacman", batch_cmd(&["sudo", "pacman", "-S", "--noconfirm"], missing.iter().map(|t| t.pacman_pkg))));
    }
    if command_exists("dnf") {
        return Some(("dnf", batch_cmd(&["sudo", "dnf", "install", "-y"], missing.iter().map(|t| t.dnf_pkg))));
    }
    None
}
