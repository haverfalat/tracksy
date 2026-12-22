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
    ui.exists(format!("Missing required tool(s): {}", names.join(", ")));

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
        ui.say("INSTALL", cmd.join(" "));
        let status = Command::new(&cmd[0]).args(&cmd[1..]).status()?;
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

fn install_plan(missing: &[Tool]) -> Option<(&'static str, Vec<Vec<String>>)> {
    if cfg!(target_os = "windows") {
        if command_exists("winget") {
            let cmds = missing
                .iter()
                .map(|t| {
                    vec![
                        "winget".into(),
                        "install".into(),
                        "-e".into(),
                        "--id".into(),
                        t.winget_id.into(),
                    ]
                })
                .collect();
            return Some(("winget", cmds));
        }
        if command_exists("scoop") {
            let mut args = vec!["scoop".into(), "install".into()];
            args.extend(missing.iter().map(|t| t.name.into()));
            return Some(("scoop", vec![args]));
        }
        if command_exists("choco") {
            let mut args = vec!["choco".into(), "install".into(), "-y".into()];
            args.extend(missing.iter().map(|t| t.name.into()));
            return Some(("choco", vec![args]));
        }
        return None;
    }

    if cfg!(target_os = "macos") {
        if command_exists("brew") {
            let mut args = vec!["brew".into(), "install".into()];
            args.extend(missing.iter().map(|t| t.brew_pkg.into()));
            return Some(("Homebrew", vec![args]));
        }
        return None;
    }

    if command_exists("apt-get") {
        let mut args = vec![
            "sudo".into(),
            "apt-get".into(),
            "install".into(),
            "-y".into(),
        ];
        args.extend(missing.iter().map(|t| t.apt_pkg.into()));
        return Some(("apt", vec![args]));
    }
    if command_exists("pacman") {
        let mut args = vec![
            "sudo".into(),
            "pacman".into(),
            "-S".into(),
            "--noconfirm".into(),
        ];
        args.extend(missing.iter().map(|t| t.pacman_pkg.into()));
        return Some(("pacman", vec![args]));
    }
    if command_exists("dnf") {
        let mut args = vec!["sudo".into(), "dnf".into(), "install".into(), "-y".into()];
        args.extend(missing.iter().map(|t| t.dnf_pkg.into()));
        return Some(("dnf", vec![args]));
    }
    None
}
