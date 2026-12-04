//! What a run's log says about its frame rate: the runtime's line once a second,
//! `5.8 fps, 171.6 ms/frame (74.6 preparing: ...), 3435 draws/frame, ...`.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// One of those lines.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Sample {
    /// Seconds since the log's first sample.
    pub at: f32,
    pub fps: f32,
    pub ms: f32,
    /// Of `ms`, the CPU's preparing.
    pub preparing: f32,
    pub draws: u32,
}

impl Sample {
    /// In the world, not a menu or a loading screen (those draw a handful).
    pub fn in_world(&self) -> bool {
        self.draws >= 800
    }
}

/// A run's log, read.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub path: PathBuf,
    pub samples: Vec<Sample>,
}

/// Figures over the world's samples.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Summary {
    pub seconds: usize,
    pub fps_median: f32,
    /// The slowest tenth's frame rate (the 10th percentile).
    pub fps_low: f32,
    pub ms_median: f32,
    pub preparing_median: f32,
    pub draws_median: u32,
}

impl Run {
    pub fn world(&self) -> impl Iterator<Item = &Sample> {
        self.samples.iter().filter(|s| s.in_world())
    }

    pub fn summary(&self) -> Option<Summary> {
        let world: Vec<&Sample> = self.world().collect();
        if world.is_empty() {
            return None;
        }
        let fps: Vec<f32> = world.iter().map(|s| s.fps).collect();
        Some(Summary {
            seconds: world.len(),
            fps_median: percentile(&fps, 0.5),
            fps_low: percentile(&fps, 0.1),
            ms_median: percentile(&world.iter().map(|s| s.ms).collect::<Vec<_>>(), 0.5),
            preparing_median: percentile(&world.iter().map(|s| s.preparing).collect::<Vec<_>>(), 0.5),
            draws_median: percentile(&world.iter().map(|s| s.draws as f32).collect::<Vec<_>>(), 0.5) as u32,
        })
    }

    /// The name shown for it: `play-1204-075512.log` as `04/12 07:55`.
    pub fn label(&self) -> String {
        label_of(&self.path)
    }
}

pub fn label_of(path: &Path) -> String {
    let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let digits: Vec<&str> = name.trim_start_matches("play-").split('-').collect();
    match digits.as_slice() {
        [d, t] if d.len() == 4 && t.len() >= 4 => format!("{}/{} {}:{}", &d[2..4], &d[0..2], &t[0..2], &t[2..4]),
        _ => name,
    }
}

fn percentile(values: &[f32], p: f32) -> f32 {
    let mut v = values.to_vec();
    v.sort_by(f32::total_cmp);
    v[((v.len() - 1) as f32 * p).round() as usize]
}

/// The number that ends right before `at` in `line`.
fn number_before(line: &str, at: usize) -> Option<f32> {
    let head = line[..at].trim_end();
    let start = head.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |i| i + 1);
    head[start..].parse().ok()
}

/// Seconds of the day of the ISO time a line starts with (after its colour codes).
fn time_of(line: &str) -> Option<f32> {
    let t = line.find('T')?;
    let clock = line.get(t + 1..t + 13)?;
    let h: f32 = clock.get(0..2)?.parse().ok()?;
    let m: f32 = clock.get(3..5)?.parse().ok()?;
    let s: f32 = clock.get(6..12)?.parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + s)
}

/// A frame-rate line, read; `None` for every other line.
pub fn parse_line(line: &str) -> Option<(Option<f32>, Sample)> {
    let fps_at = line.find(" fps, ")?;
    let ms_at = line.find(" ms/frame (")?;
    let prep_at = line[ms_at..].find(" preparing").map(|i| i + ms_at)?;
    let draws_at = line.find(" draws/frame")?;
    let sample = Sample {
        at: 0.0,
        fps: number_before(line, fps_at)?,
        ms: number_before(line, ms_at)?,
        preparing: number_before(line, prep_at)?,
        draws: number_before(line, draws_at)? as u32,
    };
    Some((time_of(line), sample))
}

pub fn parse(text: &str) -> Vec<Sample> {
    let mut first = None;
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((time, mut sample)) = parse_line(line) else { continue };
        let time = time.unwrap_or(out.len() as f32);
        let start = *first.get_or_insert(time);
        // Past midnight the clock starts again.
        sample.at = if time >= start { time - start } else { time + 86_400.0 - start };
        out.push(sample);
    }
    out
}

/// Where the runtime writes its logs: `%LOCALAPPDATA%\Leonida\logs`.
pub fn folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Leonida").join("logs"))
}

/// The game's run logs, newest first, `max` of them.
pub fn list(max: usize) -> Vec<PathBuf> {
    let Some(dir) = folder() else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut logs: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.starts_with("play-") && name.ends_with(".log")
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    logs.sort_by_key(|l| std::cmp::Reverse(l.0));
    logs.into_iter().take(max).map(|(_, p)| p).collect()
}

pub fn read(path: &Path) -> Run {
    let bytes = std::fs::read(path).unwrap_or_default();
    Run { path: path.to_path_buf(), samples: parse(&String::from_utf8_lossy(&bytes)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = "\x1b[2m2026-12-04T11:04:05.362848Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mleonida_gpu::host\x1b[0m\x1b[2m:\x1b[0m 5.8 fps, 171.6 ms/frame (74.6 preparing: copies 10.4 ms 21.4 MB, textures 0.7 ms 3.4 MB; 1.1 on the GPU; 26.6 copying back 0.7 MB), 3435 draws/frame, dropped 416";

    #[test]
    fn a_frame_rate_line_reads() {
        let (time, s) = parse_line(LINE).unwrap();
        assert_eq!((s.fps, s.ms, s.preparing, s.draws), (5.8, 171.6, 74.6, 3435));
        assert!((time.unwrap() - (11.0 * 3600.0 + 4.0 * 60.0 + 5.362848)).abs() < 0.01);
        assert!(parse_line("INFO preparing per frame, the submitting thread: 5.3 ms").is_none());
    }

    #[test]
    fn the_world_is_summed_up_without_the_menus() {
        let menu = LINE.replace("5.8 fps", "49.5 fps").replace("3435 draws", "2 draws");
        let later = LINE.replace("11:04:05", "11:04:07").replace("5.8 fps", "7.8 fps");
        let text = [menu.as_str(), LINE, later.as_str(), "other"].join("\n");
        let run = Run { path: "play-1204-075512.log".into(), samples: parse(&text) };
        assert_eq!(run.samples.len(), 3);
        assert_eq!(run.samples[2].at.round(), 2.0);
        let sum = run.summary().unwrap();
        assert_eq!(sum.seconds, 2);
        assert_eq!(sum.fps_median, 7.8);
        assert_eq!(sum.fps_low, 5.8);
        assert_eq!(run.label(), "04/12 07:55");
    }
}
