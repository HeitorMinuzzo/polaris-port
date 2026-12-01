# Skip groups

Lists of shader hashes whose draws and dispatches can be left out, a group per file, for
`LEONIDA_SKIP_FILE=<file>[;<file>...]` (diagnostics builds, read once at the start) or
`scripts\play-polaris.ps1 -Skip <group,group>`. Each file holds 16-digit hashes, one per line, and `#` comments.
They hold shader hashes only, nothing of the game.

They come from bymsec/victory-rx580 (`rx580/skip`, GPL-3.0-or-later, as this), which gathered them on an RX 580 from
the lists of Dathinel/victory-4gb (`bvh_skinning`, light probes), trustno1-coder's by way of vix0e0e/VIctory-LITE, and
groups by shader name. Their `rt` group is this tree's `rt_off_hashes.txt` and is not repeated here. What leaving a
group out did there (its mod menu's own words):

| Group | What it is | Left out there |
|---|---|---|
| `bvhskin` | ray-tracing skinning of characters | no visual loss seen |
| `killfx` | the screen effect when someone dies | before the RX 580's GPU hangs there; none seen without it in two sessions |
| `fog` | clouds and fog, all of it | no clouds, big gain |
| `fogvol` | ground fog | may leave ghosts |
| `cloudbake` | cloud data and sky light | clouds freeze |
| `farshadow` | far shadows | no gain |
| `sptrace`, `sprays`, `spfilter`, `spinject` | screen probes: ray trace, ray setup, filter, inject | light stays (there; in this tree leaving the screen-probe traces out left their outputs as garbage) |
| `probegather`, `probes` | world probes: gather, all | may lose shadow light |
| `refl` | reflections | no gain, may leave ghosts |
| `dof` | blur, lens, skin light | no gain, leaves ghosts |
| `water` | water simulation | breaks hair too, the sea may break |
| `shadow` | shadows | no gain, leaves ghosts |
| `ao` | ambient occlusion | no gain |
| `hzb`, `hzbcpu`, `cullprev` | occlusion map, CPU occluder image, previous frame culling | models may vanish: a test, not a setting |
| `bloodcut`, `blooddecal`, `ptfxhit` | blood decals, hit particles | run on a hit only |

Their "Balanced" preset left out `fog`, `fogvol`, `cloudbake`, `farshadow`, `rt`, `killfx`, `bloodcut`, `blooddecal`
and `ptfxhit`. The screen probes' `TemporalResolve` must run (the ambient light hangs on it): it is in none of these.
None of this was measured in this tree.
