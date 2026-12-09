# Skip groups

Lists of shader hashes whose draws and dispatches can be left out, a group per file, for
`LEONIDA_SKIP_FILE=<file>[;<file>...]` (diagnostics builds, read once at the start) or
`scripts\play-polaris.ps1 -Skip <group,group>`. Each file holds 16-digit hashes, one per line, and `#` comments.
They hold shader hashes only, nothing of the game.

They were gathered on an RX 580 from the lists of other forks (`bvh_skinning`, light probes) and from
groups by shader name. The `rt` group is this tree's `rt_off_hashes.txt` and is not repeated here. What leaving a
group out did there:

| Group | What it is | Left out there |
|---|---|---|
| `bvhskin` | ray-tracing skinning of characters | no visual loss seen |
| `killfx` | the screen effect when someone dies | before the RX 580's GPU hangs there; none seen without it in two sessions |
| `fog` | clouds and fog, all of it | no clouds, big gain; left out by default in `play-polaris.ps1` (indoors only the haze over the view through windows goes) |
| `fogvol` | ground fog | may leave ghosts |
| `cloudbake` | cloud data and sky light | clouds freeze |
| `farshadow` | far shadows | no gain |
| `sptrace`, `sprays`, `spfilter`, `spinject` | screen probes: ray trace, ray setup, filter, inject | light stays (there; in this tree leaving the screen-probe traces out left their outputs as garbage) |
| `spsetup` | the screen probes' main ray setup pass (`39f0e9aeb156a61c`, one of `sprays`) | left out by default in `play-polaris.ps1`: in a cell, 4% of the frame on its own and 8% with `fog`, the room's light the same in pictures A and B |
| `probegather`, `probes` | world probes: gather, all | may lose shadow light |
| `refl` | reflections | no gain, may leave ghosts |
| `dof` | blur, lens, skin light | no gain, leaves ghosts |
| `water` | water simulation | breaks hair too, the sea may break |
| `shadow` | shadows | no gain, leaves ghosts |
| `ao` | ambient occlusion | no gain |
| `hzb`, `hzbcpu`, `cullprev` | occlusion map, CPU occluder image, previous frame culling | models may vanish: a test, not a setting |
| `bloodcut`, `blooddecal`, `ptfxhit` | blood decals, hit particles | run on a hit only |
| `lampskin` | shadows of characters and skinned models in the lamps' maps (polaris-port, RX 580 timing run of 2026-12-07: ~70 of 270 ms) | to measure with `-AbSkip lampskin` |
| `mirror` | what a mirror shows (polaris-port, same run: ~16 ms in a cell with a mirror) | to measure with `-AbSkip mirror` |
| `mirrorall` | every MirrorReflection program, 703 (from OnyxLow's `reflection-shaders.txt`, VIctory runtime, GPL-3) | mirrors show nothing of characters and objects; `play-polaris.ps1 -NoReflections` |
| `cableshadow` | shadows of power lines, in the sun's cascades and the lamps' maps; the cables stay (from victory-rx580, bymsec: 1.65 ms there) | to measure with `-AbSkip cableshadow` |

Their "Balanced" preset left out `fog`, `fogvol`, `cloudbake`, `farshadow`, `rt`, `killfx`, `bloodcut`, `blooddecal`
and `ptfxhit`. The screen probes' `TemporalResolve` must run (the ambient light hangs on it): it is in none of these.
None of this was measured in this tree.
