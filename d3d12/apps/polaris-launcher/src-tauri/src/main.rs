//! polaris-port's launcher: the settings of `scripts\play-polaris.ps1` in a window (React and shadcn/ui, in `src/`),
//! the game started with them, and what the runs' logs measured. This side owns everything but the drawing: the
//! settings and where they are kept, the command, the game's process and the logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod logs;

use config::{Preset, Settings};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// The game's script while it runs, and what its end said.
#[derive(Default)]
struct Game {
    child: Option<(Child, Instant)>,
    note: Option<Note>,
}

#[derive(Clone, Serialize)]
struct Note {
    text: String,
    /// `good`, `warn` or `bad`.
    tone: &'static str,
}

#[derive(Serialize)]
struct Status {
    running: bool,
    seconds: u64,
    note: Option<Note>,
    /// The newest frame-rate line of this run's log.
    live: Option<logs::Sample>,
}

#[derive(Serialize)]
struct View {
    settings: Settings,
    preset: Option<Preset>,
    command: String,
    problem: Option<String>,
}

#[derive(Serialize)]
struct RunEntry {
    path: String,
    label: String,
}

#[derive(Serialize)]
struct RunView {
    path: String,
    label: String,
    summary: Option<logs::Summary>,
    world: Vec<logs::Sample>,
}

/// Where the settings are kept: `%APPDATA%\polaris-launcher\settings.json`.
fn settings_file() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("polaris-launcher").join("settings.json"))
}

fn view(settings: Settings) -> View {
    View { preset: settings.preset(), command: settings.command(), problem: settings.problem(), settings }
}

/// The settings kept, with the `d3d12` folder and the game's path found if they are not.
#[tauri::command]
fn load() -> View {
    let mut settings: Settings = settings_file()
        .and_then(|f| std::fs::read(f).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    if settings.repo.is_empty() || !settings.script().is_file() {
        let starts: Vec<PathBuf> =
            [std::env::current_exe().ok(), std::env::current_dir().ok()].into_iter().flatten().collect();
        if let Some(repo) = config::find_repo(&starts) {
            settings.repo = repo.to_string_lossy().into_owned();
        }
    }
    if settings.game_exe.is_empty()
        && let Some(saved) = config::saved_game_path(Path::new(&settings.repo))
    {
        settings.game_exe = saved;
    }
    view(settings)
}

/// Keeps `settings` and says what they make.
#[tauri::command]
fn save(settings: Settings) -> View {
    if let Some(file) = settings_file() {
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec_pretty(&settings) {
            let _ = std::fs::write(file, json);
        }
    }
    view(settings)
}

#[tauri::command]
fn apply_preset(settings: Settings, preset: Preset) -> View {
    let mut settings = settings;
    settings.apply(preset);
    save(settings)
}

/// polaris-port's `d3d12` folder at or above `dir`, if any.
#[tauri::command]
fn find_repo_at(dir: String) -> String {
    config::find_repo(&[PathBuf::from(&dir)]).map_or(dir, |p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn start(settings: Settings, game: tauri::State<'_, Mutex<Game>>) -> Result<(), String> {
    if let Some(problem) = settings.problem() {
        return Err(problem);
    }
    let mut game = game.lock().map_err(|_| "estado do jogo indisponível".to_string())?;
    if game.child.is_some() {
        return Err("O jogo já está rodando.".into());
    }
    let mut command = settings.command();
    if settings.keep_console {
        command.push_str("; Write-Host ''; Read-Host 'O jogo fechou. Enter fecha esta janela'");
    }
    let mut c = Command::new("powershell.exe");
    c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &command]).current_dir(&settings.repo);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NEW_CONSOLE: the script's own window, where it says what it set.
        c.creation_flags(0x0000_0010);
    }
    let child = c.spawn().map_err(|e| format!("Não consegui abrir o PowerShell: {e}"))?;
    game.child = Some((child, Instant::now()));
    game.note = Some(Note { text: "Jogo iniciado. O console mostra o que foi configurado.".into(), tone: "good" });
    Ok(())
}

/// Whether the game runs, and its newest frame-rate line.
#[tauri::command]
fn status(game: tauri::State<'_, Mutex<Game>>) -> Status {
    let Ok(mut game) = game.lock() else {
        return Status { running: false, seconds: 0, note: None, live: None };
    };
    let mut ended = None;
    if let Some((child, started)) = &mut game.child {
        match child.try_wait() {
            Ok(Some(exit)) => ended = Some((exit.success(), started.elapsed().as_secs(), exit.to_string())),
            Ok(None) => {}
            Err(e) => ended = Some((false, started.elapsed().as_secs(), e.to_string())),
        }
    }
    if let Some((ok, ran, why)) = ended {
        game.child = None;
        game.note = Some(if ok {
            Note { text: format!("O jogo fechou depois de {} min {} s.", ran / 60, ran % 60), tone: "good" }
        } else {
            Note { text: format!("O script terminou com erro ({why}). Veja o console e o log."), tone: "warn" }
        });
    }
    let Some((_, started)) = &game.child else {
        return Status { running: false, seconds: 0, note: game.note.clone(), live: None };
    };
    let seconds = started.elapsed().as_secs();
    // A log of this run: written since a little before the start.
    let begun = SystemTime::now() - started.elapsed() - Duration::from_secs(5);
    let live = logs::list(1)
        .into_iter()
        .find(|p| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t >= begun))
        .and_then(|p| logs::read(&p).samples.last().copied());
    Status { running: true, seconds, note: game.note.clone(), live }
}

#[tauri::command]
fn runs() -> Vec<RunEntry> {
    logs::list(40)
        .into_iter()
        .map(|p| RunEntry { label: logs::label_of(&p), path: p.to_string_lossy().into_owned() })
        .collect()
}

#[tauri::command]
fn run(path: String) -> Result<RunView, String> {
    let path = PathBuf::from(path);
    // Only the runtime's own logs.
    let inside = logs::folder().is_some_and(|dir| path.parent() == Some(dir.as_path()));
    if !inside {
        return Err("Esse arquivo não é um log do jogo.".into());
    }
    let run = logs::read(&path);
    Ok(RunView {
        path: run.path.to_string_lossy().into_owned(),
        label: run.label(),
        summary: run.summary(),
        world: run.world().copied().collect(),
    })
}

/// `--pagina graficos|desempenho|testes`: the page to open on (for shortcuts and screenshots).
#[tauri::command]
fn start_page() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == "--pagina").and_then(|i| args.get(i + 1)).cloned()
}

#[tauri::command]
fn open_logs() {
    if let Some(dir) = logs::folder() {
        let _ = Command::new("explorer.exe").arg(dir).spawn();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(Game::default()))
        .invoke_handler(tauri::generate_handler![
            load,
            save,
            apply_preset,
            find_repo_at,
            start,
            status,
            runs,
            run,
            start_page,
            open_logs
        ])
        .run(tauri::generate_context!())
        .expect("the launcher's window could not start");
}
