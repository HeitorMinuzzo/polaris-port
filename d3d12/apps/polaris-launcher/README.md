# Polaris launcher

A window over `scripts\play-polaris.ps1`: pick a profile (Desempenho, Equilibrado, Qualidade), tune the
distance of detail, culling, resolution, FSR 3 and the test switches, start the game (with its frame rate live
while it runs), and read what each run's log measured (median fps, the slowest tenth, CPU preparing, draws a
frame) in charts. It reads no game file. Settings are kept in `%APPDATA%\polaris-launcher\settings.json`.

Built with [Tauri 2](https://tauri.app) (Rust, `src-tauri/`: the settings, the command, the game's process and the
logs) and React with [shadcn/ui](https://ui.shadcn.com), Tailwind CSS and Recharts (`src/`: the window), drawn by
Windows' own WebView2. It is a workspace of its own: Tauri needs Rust 1.92, the runtime stays at 1.88, and the
runtime's builds carry no GUI.

## Build

Node.js 22 or newer and Rust 1.92 or newer, from this folder:

```powershell
npm ci
$env:CARGO_TARGET_DIR = 'E:/polaris-launcher-build'   # a short path: link.exe fails past 260 characters
npx tauri build --no-bundle                             # -> <target>\release\polaris-launcher.exe
```

`npx tauri dev` runs it with the window reloading on each change. Tests and lints of the Rust side:
`cargo test` and `cargo clippy --all-targets` in `src-tauri/`; the window's types: `npx tsc -b`.

The window finds the `d3d12` folder above itself or the current folder, and the game's path in
`scripts\rx580\game-path.txt` (the `.cmd` launchers' file); both can be changed on the Jogar page.
`--pagina graficos|desempenho|testes` opens on that page.
