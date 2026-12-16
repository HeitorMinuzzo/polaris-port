# 🇧🇷 polaris-port

**🇧🇷 Brazilian Project**

**A compatibility layer for Xbox Series games on modest PCs.** Performance first, graphics second: the aim is to run
on older graphics cards without mesh shaders, barycentrics or 32-lane waves, starting with the Radeon RX 580.

> [!IMPORTANT]
> This repository **contains no game, key or executable** and does not explain how to get them. You need your own
> copy, with its files already readable on disk. Nothing here decrypts or bypasses protection, and nothing goes online.
> Everything the program makes (translated shaders, caches, saves) comes from your copy and stays on your PC. Never
> share those files.

## Why this project exists

The compatibility layers this project comes from ask for a recent graphics card: Shader Model 6.6, mesh shaders and,
in practice, an NVIDIA RTX. People with simpler PCs are left out. polaris-port wants to change that, for:

- **cards without 32-lane waves** (AMD GCN: RX 470/480/570/580/590, Vega), which only run waves of 64;
- **cards without mesh shaders or barycentrics**, with the console's mesh shaders running as compute;
- **PCs with 16 GB of RAM and 6-core CPUs**, with the memory and CPU savings on together.

## Status

Tested on one PC: Radeon RX 580 8 GB, Core i5-9400F, 16 GB of RAM, Windows 11.

| Step | Status |
|---|---|
| 1. Shader translator on 64-lane-only cards | **Done.** Every runtime test passes on an RX 580, with a workaround for an AMD driver bug in wave sums of `double` |
| 2. Savings from other projects for weak PCs | **Done for now.** Lower priority for the decompression threads, memory savings, LOD and quality patches, FSR 3.1, and the `play-polaris.ps1` launcher |
| 3. Mesh shaders as compute | **Working.** The game reaches the world and draws it on the RX 580 |
| 4. Fitting in 16 GB of RAM | **Working.** The memory the card shares with the CPU (half of the RAM on Windows) no longer runs out |
| 5. Everything drawn, at a playable frame rate | **In progress** (see below) |

What a run on the RX 580 looks like now (2026-12-04): the world is drawn at **about 4 to 5 frames a second**, with
peaks of 6-7 (five runs of 3-6 minutes walking through the prison: medians of 2.7, 3.8, 3.9, 5.2 and 5.4 frames a
second; the day before, about 4). The runs differ too much from one another to say the rate went up: the draws a
frame swing from about 800 to 6,000 within one run, with where the camera looks. How fast depends a lot on where
the camera is:

| Place (same settings, `-ScratchFloor -Wave32Shared`) | Draws a frame | A frame | Frames a second |
|---|---|---|---|
| Standing in a cell, looking at the table and the windows | ~5,000 | ~305 ms | ~3.3 |
| The same cell, fog and `spsetup` left out (the new default) | ~5,000 | ~282 ms | ~3.5 |
| Walking through the prison | 3,800-4,200 | 145-240 ms | 4-7 |

New on 2026-12-04:

- **A launcher with a window** (`d3d12/apps/polaris-launcher`, Tauri + React): profiles, graphics and test settings,
  the Play button, and each run's frame rate, CPU time and draws a frame read from its log.
- **The detail distance is now held for the whole run** (`-LodMetres`, `-LodScale`, `-SmallCull`,
  `-VehicleLodBias`): the game puts its own value back some 40 s in, and a thread of ours puts ours back.
  Whether 50 m cuts draws is not known yet: `Teste-DistanciaAB.cmd` swaps between 50 m and 1000 m every 20 s in the
  same place to tell.
- **`-Wave32Pairs` was tried in the game**: the world is drawn, but white blown-out blobs show when looking at a
  window with strong sun. `-Wave32Shared` stays the default.

Measured on 2026-12-03:

- **Fog and the screen probes' main ray setup are now left out by default** (`-Skip` default
  `bvhskin,killfx,fog,spsetup`). In one run (A/B, 10 s turns) the four phases standing in the cell took 307 ms with
  both, 294 ms without the probe setup, 296 ms without fog and 282 ms without both (-8%; an earlier run of the same
  test: -14%). Pictures taken in each phase show the same room: the light, lamps and reflections do not change; only
  the haze over the view through the windows goes. `-Skip bvhskin,killfx` brings clouds and fog back.
- **Playing over a remote desktop did not change the frame rate**: standing in the same cell gave ~306 ms a frame
  remotely and ~305 ms at the PC.
- **FSR 3 frame generation is not worth it on this card yet.** It runs (`LEONIDA_FSR_FRAMEGEN=1` with `-Fsr`, AMD's
  signed DLLs), but it needs the title's FidelityFX path, which renders at 1280x720 without `-Lowest`: the real frame
  rate fell to 2-2.5 a second (up to 7,000-8,000 draws a frame), about 4-5 shown, and controls answer at the real
  rate plus the frame held back. It makes sense from about 25-30 real frames a second. The title takes only 720 lines
  there (`-FsrFrom 720`): 540 ended it with a division by zero.

What is still open:

- **The anti-aliasing (TAA) resolve** and three other compute shaders are written for groups of several 32-lane
  console waves. On a 64-lane card they only run with a test switch (`-Wave32Shared`) that puts two console waves in
  one host wave. Without it the world is black under the HUD; with it, wave operations reach across both halves, so
  the picture may be wrong in places. Offline (2026-12-04), 12 of the game's
  3,489 compute shaders are refused this way: TAA2 and TAA2U's resolve, the screen probes' G-buffer resolve, a light
  probe job sort, the local lights' gather, the water's particles and five of its tessellation passes, and the lips.
  TAA2U's resolve uses its wave only for a shortcut: two counts of lanes and branches on "every lane" (a fast path
  when the whole wave agrees), and two reads of a value that is the same in every lane. With both console waves in one
  host wave the shortcut is taken less often, which should not change the picture; the others are not checked.
  A half-wave lowering is now in (`-Wave32Pairs`, `Teste-Wave32Pares.cmd`; in the game it gives white blobs at sunny
  windows, still to be found): two console waves still share a 64-lane wave, but each keeps lane numbers, lane masks, its first lane,
  wave sums and prefixes to its own 32 lanes, as on the console. Offline all 12 translate and pass the validator, and
  a test on the RX 580 gives each half its own lanes, mask counts and first lane.
- **Some character and vehicle materials** failed to translate on a card without barycentrics ("no input row
  left", ~50 draws a frame): 309 of the game's 12,101 pixel shaders. The extra vertex inputs they need are now packed
  one column each into any free room (branch `polaris/overnight`, not yet tried in the game): offline, 274 of the 309
  translate and pass the validator. Of the 35 left, 24 more now translate and pass (2026-12-16): the f16 inputs
  packed two to a register had made each other look read per vertex; the other 11 (vehicle livery and mirror
  materials) need more than the card's 32 input registers even packed.
- **Speed**: the card is busy almost the whole frame (about 228 ms of it), and nearly all of that is the game's own
  work: the runtime's own lists take about 10 ms. The largest part is the emulated mesh shaders: some 3,800 small
  draws a frame, each separated from the next by barriers, where the card waits until everything it was given is
  done. Recording runs of them together, phase by phase (`LEONIDA_MESH_EMU_RUNS=1`), was tried and made no
  difference (192 ms a frame against 188): the barriers are not what these draws cost. Keep the browser and other programs
  closed: with 16 GB of RAM the game leaves only 2-3 GB to spare, and less makes it stall for seconds.

## Fixes made for the RX 580

These are the main changes so far, each found from a crash, hang or missing picture on the RX 580:

| Problem | Fix |
|---|---|
| GPU hang at the first world frame | Emulated indirect mesh draws used command signatures for another root signature than the one bound |
| Out of memory in the world's first minute | On AMD, each command allocator keeps 1 MB or more of shared memory once it has recorded, until it is destroyed (a reset frees nothing). About 2,600 of them were alive. Idle host lists now swap in fresh allocators (`LEONIDA_IDLE_SHED`) |
| Shared memory full of copies of title memory | Windows of title memory get a side in the card's own memory, room kept for them (`-CardWindowsMB`, `-ReserveCard`), and their CPU side is plain memory (`LEONIDA_WINDOWS_PLAIN`) |
| Black world under the HUD | The TAA resolve was refused by the translator (test switch above) |
| No hair, no particle effects | The card has no barycentrics: a geometry shader of ours now gives the pixel shader its weights and the other vertices' values (`emit/bary.rs`) |
| A frame of about 400 ms | The emulated indirect mesh draws ran in up to 4 passes each; one pass is enough here (`-MeshPasses 1`, the launcher's default): about 230 ms |
| Each emulated indirect mesh draw cost the card 75-85 µs | Their commands set root constants, which the AMD driver builds on the card (~35 µs each). A converter of ours now lays each record's groups out in a table and writes plain dispatch and draw commands: 26-42 µs |
| About 3,000 full waits a frame | An emulated mesh draw waited for every earlier shader write even right after another wait; it now waits only when something since may have written (`LEONIDA_MESH_EMU_WAIT_ALWAYS=1` waits always) |
| One barrier more than needed per emulated mesh draw | Two sets of their buffers take turns, so a set goes back to its first state in the next draw's barrier (`LEONIDA_MESH_EMU_TURNS=0` keeps one set) |

## Requirements

- **Your own copy** of the Xbox Series game the runtime supports ([d3d12/README.md](d3d12/README.md) says which
  version).
- **Windows 10 or 11, x64**, with a CPU that has AVX2.
- **A graphics card with Direct3D 12 and Shader Model 6.6.** Mesh shaders and barycentrics are no longer needed.
- **[Rust](https://rustup.rs/)** (rustup installs the pinned version by itself) and **Visual Studio 2022 Build Tools**
  with *Desktop development with C++*: the runtime is built on your PC.
- On a card as slow as the RX 580, raise Windows' GPU timeout (`TdrDelay` and `TdrDdiDelay` under
  `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers`, 60 s). The first world frames take seconds each, and with
  the default 2 s Windows resets the card. With 16 GB of RAM, keep RAM plus page file at 40 GB or more, on an SSD.

## Build and test

```powershell
git clone --recursive https://github.com/HeitorMinuzzo/polaris-port
cd polaris-port\d3d12
cargo build --locked --profile diag -p leonida --features diagnostics,mimalloc
cargo test --workspace --exclude xtask --locked -- --skip depth_bounds_pipeline_loads_and_filters_draws
```

On Windows, if linking fails with `LNK1104`, the build folder's path went past 260 characters. Use a short folder,
for example `$env:CARGO_TARGET_DIR = "$env:USERPROFILE\polaris-build"`.

No test needs game files. The repository's Python tools that need the `third_party/rpf9-explorer` submodule need the
`--recursive` clone above.

## Play

For a modest PC (6 cores, 16 GB of RAM, an 8 GB card without DLSS), the launcher
[`d3d12/scripts/play-polaris.ps1`](d3d12/scripts/play-polaris.ps1) turns on the memory and GPU savings at once, with
the Series S profile and dynamic resolution from 540 lines:

```powershell
.\d3d12\scripts\play-polaris.ps1 -Exe "<path to your copy's executable>"
```

On an RX 580, the shortcuts in [`d3d12/scripts/rx580`](d3d12/scripts/rx580/README.md) are easier: each asks once
where your copy is. Today, `Teste-Wave32.cmd` is the one that draws the world. `Teste-Medir.cmd` runs the same
setup and writes where each frame's time goes (stand still in the world for about 10 minutes); `Teste-MedirPlaca.cmd`
times each of the game's commands on the card.

| Option | What it does |
|---|---|
| `-Lowest 480` | the lowest height of the dynamic resolution (540 by default) |
| `-NoWaterLight` | leaves out the water's light passes: darker water, less GPU work |
| `-NoLampShadows` | characters and other skinned models cast no shadow in the lamps' maps (the sun's shadows stay): some 70 of the card's 270 ms a frame in a cell on the RX 580, not yet measured on its own. `Teste-SombrasEspelhoAB.cmd` |
| `-NoMirror` | mirrors show no characters or objects (some 16 ms there) |
| `-NoReflections` | leaves out every mirror reflection program, 703 from OnyxLow's list (VIctory runtime, GPL-3), not only the heaviest ones `-NoMirror` cuts |
| `-Output 1280x720` | the game's output size, 1280x720 or 1664x936 (1080 lines by default): written into its live settings, as OnyxLow runs on an RX 580 (17-19 fps there). `-Lowest` then counts from this height. Experimental here: the interface keeps its own layout size |
| `-Peds 50` | pedestrians the game spawns, in percent (100 by default; 0 none, mission characters stay). After OnyxLow |
| `-TrafficMetres 30` | vehicles further than this many metres go sooner (off by default). After OnyxLow |
| `-TextureMax 1024` | no texture in video memory has a side over this many texels: its largest levels are left out (off by default; OnyxLow's runtime uses 1024). Less video memory and upload, blurrier near textures |
| `-StreamBound` | copies vertices only up to the next texture: less video memory, but a mistake shows as warped models |
| `-Fsr` | AMD FSR 3.1 makes the 1080-line picture instead of the game's upscaler (see below) |
| `-Fsr -FsrFrom 720` | the height FSR starts from: 720 only (the game's FidelityFX path takes 1280x720 and nothing lower; 540 ended the game) |
| `-Patches lowest` | lower quality written into the game's code in memory: `low` (default) lowers volumetrics, detail distance, trees, water, reflections and terrain; `lowest` also removes sun shadows; `none` leaves it as the game sets it. Files on disk are not touched, and nothing is written if a site does not have the expected bytes |
| `-Skip balanced` | groups of passes left out ([list](d3d12/scripts/skip/README.md)): `bvhskin,killfx,fog,spsetup` by default (clouds and fog, and the screen probes' main ray setup: about 8% of a frame, indoors the picture the same); `-Skip bvhskin,killfx` brings clouds and fog back; `balanced` also removes ground fog, cloud baking, far shadows, blood and impact particles; `none` removes nothing |
| `-TitleHighest as-set` | the priority of the game's "highest" threads (-1 by default, below normal: on 6 cores they took every core and starved the threads the frame waits for) |
| `-Ram auto` | caps the process's working set so RAM stays free (an eighth of the PC's RAM: 2 GB of 16 GB). A number is a fixed cap in MB; `off` (default) sets none |
| `-CardWindowsMB 3072` | how much of the windows of title memory go to the card's memory (3072 by default; 0 turns it off) |
| `-ReserveCard 1` | keeps the card's room for those windows ahead of textures (1 by default; 0 turns it off) |
| `-IdleShed 1` | idle host lists give their command allocators back (1 by default; 0 turns it off) |
| `-Wave32Shared` | runs compute shaders of several 32-lane console waves two to a 64-lane wave (a test: brings the world back, may be wrong in places) |
| `-Wave32Pairs` | the same, but each console wave keeps its wave operations to its own 32 lanes, as on the console (a test, not yet tried in the game) |
| `-LodMetres 50` | the distance detailed models are drawn to, in metres, held for the whole run (off by default: `-Patches low` already puts it at 97 m; 50 cuts nearer). After VIctory-xmem |
| `-AbDetail lod` | a test: every 20 s the detail distance swaps between 50 m and 1000 m, said in the log (`detail A/B: now`), so standing still shows what it is worth in draws per frame in one place (`cull`: the small-object threshold at 1 and 16). `Teste-DistanciaAB.cmd` |
| `-HeapFirstLane` | a test, after larp-amd: pixel programs read a descriptor index that is the same in every lane as one value for the wave, so AMD's driver need not loop over the lanes (on RDNA 2 it fixed lost devices). `Teste-IndicePorOnda.cmd` |
| `-ShaderWaitMs 8` | a test, after larp-amd: a frame waits at most that long for shaders being made (10,000 ms by default), so new things show up a moment later instead of the picture stopping. `Teste-EsperaCurta.cmd` |
| `-MeshVsSkip` | a test: the vertex shader of the emulated mesh draws reads nothing for culled triangles, most of a small group's 128 slots (`d3d12/docs/plan-mesh-emulation.md`). `Teste-MeshPulaDescartados.cmd` |
| `-MeshIndexed` | a test: the emulated mesh draws become indexed draws where the pixel shader needs nothing per triangle, the vertex shader run once a vertex instead of 384 times a group (`d3d12/docs/plan-mesh-emulation.md`, step 3). `Teste-MeshIndexado.cmd` |
| `-AbIndexed` | a test: `-MeshIndexed` by turns in one run, the emulated mesh draws indexed and plain every 10 s (`LEONIDA_EXP_MESH_NOT_INDEXED`). `Teste-MeshIndexadoAB.cmd` |
| `-ResidencyPriority` | a test, after larp's `residency.rs`: video memory residency priorities, so a full 8 GB card evicts read-only textures and staging memory before render targets, depth and written buffers. `Teste-PrioridadeVram.cmd` |
| `-AbOnePixel` | a test, with `-AbSkip`: every mesh draw draws one pixel by turns, so a set's cost splits into its vertices and its pixels. `Teste-SombrasPixelAB.cmd` |
| `-LodScale` / `-SmallCull` / `-VehicleLodBias` | the same as scale (`S * 950 + 50` m), small-object culling and lower vehicle models, held for the run (off by default, which leaves `-Patches low`'s 0.05, 3.5 and 1.5) |
| `-MeshPasses 1` | passes of an emulated indirect mesh draw (1 by default; 0 leaves the runtime's 4) |
| `-Measure` | a diagnostics run: timelines of a few frames, the card's time on the runtime's own lists and on the game's, the runs of mesh draws, and a profile of the runtime's threads, into the log folder (do not read its frame rate) |
| `-CardTiming` | times each of the game's commands on the card, by kind (a slow diagnostics run) |
| `-DryRun` | shows the settings that would be used, and stops |

`-Fsr` needs AMD's signed DLL, `amd_fidelityfx_upscaler_dx12.dll` (FidelityFX SDK 2.x, `signedbin` folder, on AMD's
GitHub), in `d3d12\amd-sdk\FidelityFX\bin` or the folder given by `-FidelityFxDir`. Without it the game runs as
before. The DLL's signature is checked before it is loaded.

The launcher also takes every option of [`d3d12/scripts/play-nvidia.ps1`](d3d12/scripts/play-nvidia.ps1). In the
game, F1 opens the settings and F3 the panel of numbers (fps, memory).

The game's own settings file also helps on a weak card: lowering `lodScale`, `smallCullThreshold`, `vehicleLodBias`
and `grassLod` under `advancedGraphics` (with the game closed, after a backup) cut the draws a frame by about a
quarter on the RX 580, and kept memory steady.

## What changed from the upstream project

- `leonida-shader`:
  - finds the card's narrowest wave (`WaveLaneCountMin`); a group of 32 threads or fewer runs whole in one 64-lane
    wave without declaring `WaveSize(32)`, and the wave sum of `double` uses a tree of lane reads where the driver is
    wrong (`LEONIDA_HOST_MIN_WAVE` forces the value in offline translation);
  - on a card without barycentrics, a geometry shader that gives pixel shaders their weights and the other vertices'
    values (`emit/bary.rs`, `barycentric_gs`);
  - `LEONIDA_WAVE32_SHARED`, the test switch for groups of several 32-lane waves on a 64-lane card.
- `leonida-hle`: the decompression threads run below normal (`LEONIDA_DSTORAGE_PRIORITY`,
  `LEONIDA_DSTORAGE_WORKERS`).
- `leonida-gpu`:
  - `LEONIDA_STREAM_BOUND` and `LEONIDA_LOOSE_READ`, memory savings;
  - AMD FSR 3.1 instead of the game's upscale (`LEONIDA_UPSCALE=fsr`, `fsr/upscale.rs`), for cards
    without DLSS; it also steps in when DLSS was asked for and could not run;
  - for 16 GB of RAM: idle host lists give their command allocators back (`LEONIDA_IDLE_SHED`), and the CPU side of
    windows with a side on the card is plain memory (`LEONIDA_WINDOWS_PLAIN`);
  - the emulated indirect mesh draws use the command signatures of the pipeline form that is bound (the RX 580's
    first-frame hang);
  - the indirect path of the emulated mesh draws is this fork's own: a converter shader
    (`indirect/mesh_emu.rs`) lays out the groups of every record in a table and writes plain commands without root
    constants, the draws wait for earlier writes only when needed, and two sets of buffers take turns;
  - diagnostics for a slow card: `LEONIDA_OWN_STAMPS` (the card's time on the runtime's own lists, now with the
    state preludes), `LEONIDA_INDIRECT_RUNS` (how many mesh draws come in a row) and the launcher's `-Measure`.
- Made for the RX 580:
  - `leonida-loader`: `LEONIDA_PATCH`, byte patches written into the game's image in memory, each checked against the
    expected bytes;
  - `leonida-gpu`: `LEONIDA_SKIP_FILE`, lists of passes left out (`d3d12/scripts/skip`);
  - `leonida-hle`: `LEONIDA_TITLE_HIGHEST`, the priority of the game's highest threads;
  - `leonida-shader` and `leonida-gpu`: emulated mesh shaders for cards without them (Polaris, Vega, Pascal). The
    game's mesh shader becomes a compute shader that writes vertices and primitives to a buffer, and a vertex shader
    draws them; indirect calls go through a small shader that writes each pass's commands. On by itself when the card
    has no mesh shaders (`LEONIDA_MESH_EMULATE=1` forces it, `=0` turns it off; `LEONIDA_MESH_EMU_MB` and
    `LEONIDA_MESH_EMU_PASSES` set the buffer size and the passes). The compute and vertex shaders that emulate a mesh
    shader are ported from Simo (@Nharzallah)'s SimLauncher code, on EduBertozzi's original design; the indirect
    path was rewritten here (above).
- `leonida-hle`: `LEONIDA_RAM_MB`, a cap on the process's working set (`auto`: follows free RAM, leaving
  `LEONIDA_RAM_FREE_MB` available; `ram_budget.rs`).
- `d3d12/scripts/play-polaris.ps1` and `d3d12/scripts/rx580`: the launcher and shortcuts for modest PCs.

Every option is in [d3d12/docs/switches.md](d3d12/docs/switches.md).

## Credits

This project is a fork and carries on the work of others, under the same license:

- [Leonida](https://github.com/ProjectLeonida/mandy), the project this fork was taken from.
- [VIctory](https://github.com/Marvisak/VIctory) by Marvisak and its contributors, where the Direct3D 12 runtime
  comes from.
- Simo (@Nharzallah), author of SimLauncher, whose emulated mesh shader code is the base of the mesh emulation: the
  compute and vertex shaders a mesh shader becomes; and EduBertozzi, whose original design that emulation follows.
  The indirect path, its converter and the performance work since are this fork's.
- Other forks of VIctory whose findings were ported here (GPL-3.0): VIctory-xmem (the held LOD distance and culling),
  victory-rx580 (the `-Patches low` quality patches) and [larp-amd](https://github.com/iceboerg00/larp-amd), from
  gamingwithhomie's larp (heap indices read once a wave, the short shader wait), and
  [larp](https://github.com/gamingwithhomie/larp) itself (the video memory residency priorities), and OnyxLow with its
  VIctory runtime (the output size, pedestrian and traffic patches, the mirror reflection list and the texture size limit).
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa), [LLVM](https://llvm.org/),
  [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools), [libHttpClient](https://github.com/microsoft/libHttpClient)
  and [rpf9-explorer](https://github.com/breadbbbb/rpf9-explorer), used as references or as third-party code.

The full authorship of every change is in the git history.

This project has no connection with Microsoft/Xbox, AMD, NVIDIA or the owners of any game. All trademarks belong to
their owners.

## License

GPLv3 (or any later version). See [LICENSE](LICENSE). Third-party code keeps its own license.
