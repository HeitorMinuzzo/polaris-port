// The launcher's Rust side (src-tauri/src/main.rs): its commands and the shapes they pass.
import { invoke } from "@tauri-apps/api/core"
import { open } from "@tauri-apps/plugin-dialog"

export type Wave32 = "off" | "shared" | "pairs"
export type Skip = "default" | "clouds" | "balanced" | "none"
export type Patches = "low" | "lowest" | "none"
export type Preset = "performance" | "balanced" | "quality"
export type AbDetail = "off" | "lod" | "cull"
export type AbPasses = "off" | "shadows" | "pixels" | "indexed"

export interface Settings {
  game_exe: string
  repo: string
  lod_metres: number | null
  small_cull: number | null
  vehicle_lod_bias: number | null
  patches: Patches
  skip: Skip
  lowest: number
  no_water_light: boolean
  no_lamp_shadows: boolean
  no_mirror: boolean
  no_reflections: boolean
  output: number
  peds: number
  traffic_metres: number
  texture_max: number
  fsr: boolean
  frame_gen: boolean
  fidelityfx_dir: string
  wave32: Wave32
  log: boolean
  scratch_floor: boolean
  no_emu_draw: boolean
  no_emu_indirect: boolean
  mesh_one_pixel: boolean
  loop_limit: boolean
  in_place: boolean
  short_lists: boolean
  measure: boolean
  card_timing: boolean
  mesh_vs_skip: boolean
  mesh_indexed: boolean
  heap_first_lane: boolean
  short_shader_wait: boolean
  residency_priority: boolean
  ab_detail: AbDetail
  ab_passes: AbPasses
  keep_console: boolean
}

export interface View {
  settings: Settings
  preset: Preset | null
  command: string
  problem: string | null
}

export interface Sample {
  at: number
  fps: number
  ms: number
  preparing: number
  draws: number
}

export interface Summary {
  seconds: number
  fps_median: number
  fps_low: number
  ms_median: number
  preparing_median: number
  draws_median: number
}

export interface Note {
  text: string
  tone: "good" | "warn" | "bad"
}

export interface Status {
  running: boolean
  seconds: number
  note: Note | null
  live: Sample | null
}

export interface RunEntry {
  path: string
  label: string
}

export interface RunView {
  path: string
  label: string
  summary: Summary | null
  world: Sample[]
}

export const api = {
  load: () => invoke<View>("load"),
  save: (settings: Settings) => invoke<View>("save", { settings }),
  applyPreset: (settings: Settings, preset: Preset) => invoke<View>("apply_preset", { settings, preset }),
  findRepoAt: (dir: string) => invoke<string>("find_repo_at", { dir }),
  start: (settings: Settings) => invoke<void>("start", { settings }),
  status: () => invoke<Status>("status"),
  runs: () => invoke<RunEntry[]>("runs"),
  run: (path: string) => invoke<RunView>("run", { path }),
  openLogs: () => invoke<void>("open_logs"),
  startPage: () => invoke<string | null>("start_page"),
  pickFile: async () => {
    const file = await open({ multiple: false, filters: [{ name: "Executável", extensions: ["exe"] }] })
    return typeof file === "string" ? file : null
  },
  pickFolder: async () => {
    const dir = await open({ directory: true, multiple: false })
    return typeof dir === "string" ? dir : null
  },
}

/** The colour class of a frame rate: green from 20, amber from 10, red under. */
export function fpsTone(fps: number) {
  return fps >= 20 ? "text-good" : fps >= 10 ? "text-warn" : "text-bad"
}
