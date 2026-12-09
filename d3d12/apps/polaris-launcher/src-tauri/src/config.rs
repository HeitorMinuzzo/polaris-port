//! What the launcher sets, and the `play-polaris.ps1` command made of it.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// How compute programs written for console waves of 32 run on a card of 64 lanes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wave32 {
    /// Refused, as without a switch (the world goes black: TAA2U's resolve is one of them).
    Off,
    /// Two console waves to a host wave (`-Wave32Shared`).
    Shared,
    /// The same, each keeping its wave operations to its own 32 lanes (`-Wave32Pairs`).
    Pairs,
}

/// Groups of passes left out (`-Skip`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Skip {
    /// The script's own: bvhskin,killfx,fog,spsetup.
    Default,
    /// Clouds and outdoor haze back: bvhskin,killfx.
    Clouds,
    /// Another fork's preset: also ground fog, cloud baking, far shadows, blood and hit particles.
    Balanced,
    /// Every pass in.
    None,
}

/// The quality settings written into the title's code (`-Patches`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Patches {
    Low,
    Lowest,
    None,
}

/// One detail setting swapped between its two ends every 20 s in one run (`-AbDetail`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AbDetail {
    Off,
    /// The models' distance: 50 m against 1000 m.
    Lod,
    /// Small objects culled: 1 against 16.
    Cull,
}

/// Passes left out and back in every 10 s in one run (`-AbSkip`, `-AbOnePixel`), to measure them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AbPasses {
    Off,
    /// The characters' shadows in the lamps' maps and the mirror (`-AbSkip 'lampskin,mirror'`).
    Shadows,
    /// Those shadows with every mesh draw at one pixel by turns: vertices against pixels
    /// (`-AbSkip 'lampskin' -AbOnePixel`).
    Pixels,
    /// The emulated mesh draws indexed and plain by turns (`-AbIndexed`).
    Indexed,
}

/// The three starting points the first page offers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    Performance,
    Balanced,
    Quality,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The executable of the user's own copy of the game.
    pub game_exe: String,
    /// polaris-port's `d3d12` folder (where `scripts\play-polaris.ps1` is).
    pub repo: String,

    /// The distance detailed models reach, in metres; `None` leaves the 97 m of `-Patches low`.
    pub lod_metres: Option<f32>,
    /// Small objects culled sooner the higher; `None` leaves the patches' 3.5.
    pub small_cull: Option<f32>,
    /// Lower vehicle models the higher; `None` leaves the patches' 1.5.
    pub vehicle_lod_bias: Option<f32>,
    pub patches: Patches,
    pub skip: Skip,
    /// The lowest height of the title's dynamic resolution.
    pub lowest: u32,
    pub no_water_light: bool,
    /// Characters cast no shadow in the lamps' maps (`-NoLampShadows`): some 70 of 270 ms a frame on the
    /// RX 580 in a cell (2026-12-07), the sun's shadows stay.
    pub no_lamp_shadows: bool,
    /// Mirrors show no characters or objects (`-NoMirror`): some 16 ms there.
    pub no_mirror: bool,
    /// Every mirror reflection program left out, 703 from OnyxLow's list (`-NoReflections`).
    pub no_reflections: bool,
    /// The title's output height: 720 or 936 (`-Output 1280x720`, `1664x936`); 0 its own 1080.
    pub output: u32,
    /// Pedestrians the title makes, in percent (`-Peds`; 100: as it ships).
    pub peds: u32,
    /// Vehicles further than this go sooner, in metres (`-TrafficMetres`; 0: as it ships).
    pub traffic_metres: u32,
    /// The largest side of a texture in video memory (`-TextureMax`; 0: no limit).
    pub texture_max: u32,
    pub fsr: bool,
    pub frame_gen: bool,
    pub fidelityfx_dir: String,

    pub wave32: Wave32,
    pub log: bool,
    pub scratch_floor: bool,
    pub no_emu_draw: bool,
    pub no_emu_indirect: bool,
    pub mesh_one_pixel: bool,
    pub loop_limit: bool,
    pub in_place: bool,
    pub short_lists: bool,
    pub measure: bool,
    pub card_timing: bool,
    /// Tests of 2026-12-04 to 06, off by default: the emulated mesh draws' vertex shader skips culled
    /// triangles (`-MeshVsSkip`), the emulated mesh draws indexed (`-MeshIndexed`), heap indices read once a
    /// wave in pixel shaders (`-HeapFirstLane`), 8 ms of waiting for shaders a frame (`-ShaderWaitMs 8`), and
    /// the detail A/B run (`-AbDetail`).
    pub mesh_vs_skip: bool,
    pub mesh_indexed: bool,
    pub heap_first_lane: bool,
    pub short_shader_wait: bool,
    /// Video memory residency priorities (`-ResidencyPriority`).
    pub residency_priority: bool,
    pub ab_detail: AbDetail,
    pub ab_passes: AbPasses,
    /// The console window stays open when the game ends, to read what it said.
    pub keep_console: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            game_exe: String::new(),
            repo: String::new(),
            // Jogar.cmd's 50 m (the detail A/B of 2026-12-07: about +35% fps against 1000 m).
            lod_metres: Some(50.0),
            small_cull: None,
            vehicle_lod_bias: None,
            patches: Patches::Low,
            skip: Skip::Default,
            lowest: 540,
            no_water_light: false,
            no_lamp_shadows: false,
            no_mirror: false,
            no_reflections: false,
            output: 0,
            peds: 100,
            traffic_metres: 0,
            texture_max: 0,
            fsr: false,
            frame_gen: false,
            fidelityfx_dir: String::new(),
            wave32: Wave32::Shared,
            log: true,
            scratch_floor: true,
            no_emu_draw: false,
            no_emu_indirect: false,
            mesh_one_pixel: false,
            loop_limit: false,
            in_place: false,
            short_lists: false,
            measure: false,
            card_timing: false,
            mesh_vs_skip: false,
            mesh_indexed: false,
            heap_first_lane: false,
            short_shader_wait: false,
            residency_priority: false,
            ab_detail: AbDetail::Off,
            ab_passes: AbPasses::Off,
            keep_console: true,
        }
    }
}

impl Settings {
    /// Applies a preset's graphics (the game path, folders and tests stay).
    pub fn apply(&mut self, preset: Preset) {
        match preset {
            Preset::Performance => {
                self.lod_metres = Some(50.0);
                self.small_cull = None;
                self.vehicle_lod_bias = None;
                self.patches = Patches::Low;
                self.skip = Skip::Balanced;
                self.lowest = 480;
                self.no_water_light = true;
            }
            Preset::Balanced => {
                self.lod_metres = Some(50.0);
                self.small_cull = None;
                self.vehicle_lod_bias = None;
                self.patches = Patches::Low;
                self.skip = Skip::Default;
                self.lowest = 540;
                self.no_water_light = false;
            }
            Preset::Quality => {
                self.lod_metres = Some(200.0);
                self.small_cull = Some(2.0);
                self.vehicle_lod_bias = Some(0.5);
                self.patches = Patches::Low;
                self.skip = Skip::Clouds;
                self.lowest = 720;
                self.no_water_light = false;
            }
        }
    }

    /// The preset these graphics are, if any.
    pub fn preset(&self) -> Option<Preset> {
        [Preset::Performance, Preset::Balanced, Preset::Quality].into_iter().find(|&p| {
            let mut s = self.clone();
            s.apply(p);
            s.lod_metres == self.lod_metres
                && s.small_cull == self.small_cull
                && s.vehicle_lod_bias == self.vehicle_lod_bias
                && s.patches == self.patches
                && s.skip == self.skip
                && s.lowest == self.lowest
                && s.no_water_light == self.no_water_light
        })
    }

    /// The launcher script.
    pub fn script(&self) -> PathBuf {
        Path::new(&self.repo).join("scripts").join("play-polaris.ps1")
    }

    /// `play-polaris.ps1`'s arguments, each a PowerShell token (values single-quoted), and the settings it takes
    /// only through `-More`.
    pub fn arguments(&self) -> (Vec<String>, Vec<(&'static str, String)>) {
        let mut a = vec!["-Exe".to_string(), quote(&self.game_exe)];
        let mut flag = |on: bool, name: &str| {
            if on {
                a.push(format!("-{name}"));
            }
        };
        flag(self.log, "Log");
        flag(self.scratch_floor, "ScratchFloor");
        flag(self.wave32 == Wave32::Shared, "Wave32Shared");
        flag(self.wave32 == Wave32::Pairs, "Wave32Pairs");
        flag(self.no_water_light, "NoWaterLight");
        flag(self.no_lamp_shadows, "NoLampShadows");
        flag(self.no_mirror, "NoMirror");
        flag(self.no_reflections, "NoReflections");
        flag(self.no_emu_draw, "NoEmuDraw");
        flag(self.no_emu_indirect, "NoEmuIndirect");
        flag(self.mesh_one_pixel, "MeshOnePixel");
        flag(self.in_place, "InPlace");
        flag(self.measure, "Measure");
        flag(self.card_timing, "CardTiming");
        flag(self.fsr, "Fsr");
        flag(self.mesh_vs_skip, "MeshVsSkip");
        flag(self.mesh_indexed, "MeshIndexed");
        flag(self.heap_first_lane, "HeapFirstLane");
        flag(self.residency_priority, "ResidencyPriority");
        let mut value = |name: &str, v: String| {
            a.push(format!("-{name}"));
            a.push(v);
        };
        if let Some(m) = self.lod_metres {
            value("LodMetres", number(m));
        }
        if let Some(t) = self.small_cull {
            value("SmallCull", number(t));
        }
        if let Some(b) = self.vehicle_lod_bias {
            value("VehicleLodBias", number(b));
        }
        if self.patches != Patches::Low {
            value("Patches", quote(if self.patches == Patches::Lowest { "lowest" } else { "none" }));
        }
        match self.skip {
            Skip::Default => {}
            Skip::Clouds => value("Skip", quote("bvhskin,killfx")),
            Skip::Balanced => value("Skip", quote("balanced")),
            Skip::None => value("Skip", quote("none")),
        }
        if !self.fsr && self.lowest != 540 {
            value("Lowest", quote(&self.lowest.to_string()));
        }
        if self.fsr && !self.fidelityfx_dir.trim().is_empty() {
            value("FidelityFxDir", quote(self.fidelityfx_dir.trim()));
        }
        match self.output {
            720 => value("Output", quote("1280x720")),
            936 => value("Output", quote("1664x936")),
            _ => {}
        }
        if self.peds < 100 {
            value("Peds", self.peds.to_string());
        }
        if self.traffic_metres > 0 {
            value("TrafficMetres", self.traffic_metres.min(1000).to_string());
        }
        if self.texture_max > 0 {
            value("TextureMax", self.texture_max.min(16384).to_string());
        }
        if self.loop_limit {
            value("LoopLimit", "4096".into());
        }
        if self.short_lists {
            value("TrimS", "5".into());
        }
        if self.short_shader_wait {
            value("ShaderWaitMs", "8".into());
        }
        match self.ab_detail {
            AbDetail::Off => {}
            AbDetail::Lod => value("AbDetail", quote("lod")),
            AbDetail::Cull => value("AbDetail", quote("cull")),
        }
        match self.ab_passes {
            AbPasses::Off => {}
            AbPasses::Shadows => value("AbSkip", quote("lampskin,mirror")),
            AbPasses::Pixels => {
                value("AbSkip", quote("lampskin"));
                a.push("-AbOnePixel".into());
            }
            AbPasses::Indexed => a.push("-AbIndexed".into()),
        }
        let mut more = Vec::new();
        if self.fsr && self.frame_gen {
            more.push(("LEONIDA_FSR_FRAMEGEN", "1".to_string()));
        }
        (a, more)
    }

    /// The PowerShell command that starts the game with these settings.
    pub fn command(&self) -> String {
        let (args, more) = self.arguments();
        let mut c = format!("& {} {}", quote(&self.script().to_string_lossy()), args.join(" "));
        if !more.is_empty() {
            let pairs: Vec<String> = more.iter().map(|(k, v)| format!("{k} = {}", quote(v))).collect();
            c.push_str(&format!(" -More @{{ {} }}", pairs.join("; ")));
        }
        c
    }

    /// What is missing before the game can start, in the user's words; `None` when nothing is.
    pub fn problem(&self) -> Option<String> {
        if self.game_exe.trim().is_empty() {
            return Some("Escolha o executável do jogo.".into());
        }
        if !Path::new(&self.game_exe).is_file() {
            return Some("O executável do jogo não foi encontrado nesse caminho.".into());
        }
        if !self.script().is_file() {
            return Some("Não achei scripts\\play-polaris.ps1: indique a pasta d3d12 do polaris-port.".into());
        }
        None
    }
}

/// A PowerShell single-quoted string.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// A number as PowerShell reads it, without needless digits.
fn number(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// polaris-port's `d3d12` folder: the first of `starts` or their parents that holds the launcher script.
pub fn find_repo(starts: &[PathBuf]) -> Option<PathBuf> {
    starts.iter().flat_map(|s| s.ancestors()).find_map(|dir| {
        if dir.join("scripts").join("play-polaris.ps1").is_file() {
            return Some(dir.to_path_buf());
        }
        let d3d12 = dir.join("d3d12");
        d3d12.join("scripts").join("play-polaris.ps1").is_file().then_some(d3d12)
    })
}

/// The game path the `.cmd` launchers kept (`scripts\rx580\game-path.txt`).
pub fn saved_game_path(repo: &Path) -> Option<String> {
    let text = std::fs::read_to_string(repo.join("scripts").join("rx580").join("game-path.txt")).ok()?;
    let line = text.lines().next()?.trim().trim_matches('"').to_string();
    (!line.is_empty()).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings { game_exe: r"E:\Games\X\game.exe".into(), repo: r"E:\p\d3d12".into(), ..Settings::default() }
    }

    #[test]
    fn the_defaults_are_the_cmd_launchers() {
        let (args, more) = settings().arguments();
        assert_eq!(args, ["-Exe", r"'E:\Games\X\game.exe'", "-Log", "-ScratchFloor", "-Wave32Shared", "-LodMetres", "50"]);
        assert!(more.is_empty());
        assert_eq!(settings().preset(), Some(Preset::Balanced));
    }

    #[test]
    fn the_performance_preset_cuts_at_fifty_metres() {
        let mut s = settings();
        s.apply(Preset::Performance);
        let (args, _) = s.arguments();
        let joined = args.join(" ");
        for want in ["-NoWaterLight", "-LodMetres 50", "-Skip 'balanced'", "-Lowest '480'"] {
            assert!(joined.contains(want), "{joined}");
        }
        assert_eq!(s.preset(), Some(Preset::Performance));
        s.lod_metres = Some(60.0);
        assert_eq!(s.preset(), None);
    }

    #[test]
    fn frame_generation_goes_through_more_and_needs_fsr() {
        let mut s = settings();
        s.frame_gen = true;
        assert!(s.arguments().1.is_empty());
        s.fsr = true;
        s.fidelityfx_dir = r"E:\ffx".into();
        s.lowest = 480;
        let c = s.command();
        assert!(c.starts_with(r"& 'E:\p\d3d12\scripts\play-polaris.ps1' -Exe"), "{c}");
        assert!(c.contains(r"-Fsr") && c.contains(r"-FidelityFxDir 'E:\ffx'"), "{c}");
        assert!(!c.contains("-Lowest"), "FSR renders from 720 lines: {c}");
        assert!(c.ends_with("-More @{ LEONIDA_FSR_FRAMEGEN = '1' }"), "{c}");
    }

    #[test]
    fn the_new_tests_become_their_switches() {
        let mut s = settings();
        s.mesh_vs_skip = true;
        s.mesh_indexed = true;
        s.heap_first_lane = true;
        s.short_shader_wait = true;
        s.residency_priority = true;
        s.ab_detail = AbDetail::Lod;
        s.ab_passes = AbPasses::Shadows;
        let joined = s.arguments().0.join(" ");
        for want in ["-MeshVsSkip", "-MeshIndexed", "-HeapFirstLane", "-ResidencyPriority", "-ShaderWaitMs 8", "-AbDetail 'lod'", "-AbSkip 'lampskin,mirror'"] {
            assert!(joined.contains(want), "{joined}");
        }
        assert_eq!(s.preset(), Some(Preset::Balanced), "tests are not graphics");
        s.ab_passes = AbPasses::Pixels;
        let joined = s.arguments().0.join(" ");
        assert!(joined.contains("-AbSkip 'lampskin' -AbOnePixel"), "{joined}");
        s.ab_passes = AbPasses::Indexed;
        assert!(s.arguments().0.contains(&"-AbIndexed".to_string()));
    }

    #[test]
    fn lamp_shadows_and_mirror_become_their_switches() {
        let mut s = settings();
        s.no_lamp_shadows = true;
        s.no_mirror = true;
        let joined = s.arguments().0.join(" ");
        assert!(joined.contains("-NoLampShadows") && joined.contains("-NoMirror"), "{joined}");
    }

    #[test]
    fn onyxlow_options_become_their_switches() {
        let mut s = settings();
        let joined = s.arguments().0.join(" ");
        for off in ["-NoReflections", "-Output", "-Peds", "-TrafficMetres", "-TextureMax"] {
            assert!(!joined.contains(off), "off by default: {joined}");
        }
        s.no_reflections = true;
        s.output = 720;
        s.peds = 50;
        s.traffic_metres = 30;
        s.texture_max = 1024;
        let joined = s.arguments().0.join(" ");
        for want in ["-NoReflections", "-Output '1280x720'", "-Peds 50", "-TrafficMetres 30", "-TextureMax 1024"] {
            assert!(joined.contains(want), "{joined}");
        }
        s.output = 936;
        assert!(s.arguments().0.join(" ").contains("-Output '1664x936'"));
    }

    #[test]
    fn quotes_and_numbers_read_back() {
        assert_eq!(quote("it's"), "'it''s'");
        assert_eq!(number(50.0), "50");
        assert_eq!(number(3.5), "3.5");
        assert_eq!(number(0.25), "0.25");
    }
}
