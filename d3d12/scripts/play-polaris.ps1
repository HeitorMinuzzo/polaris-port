# polaris-port: the settings for a weak PC (6 cores, 16 GB of RAM, an 8 GB card without DLSS such as the RX 580):
# Series S, the title's own dynamic resolution from 540 lines up, and the memory and pass savings other ports
# measured, all at once.
#   scripts\play-polaris.ps1 -Exe <path of your own copy's executable> [other play-nvidia.ps1 switches]
#
# What it sets, and where each came from:
# - LEONIDA_WINDOW_KB=1024, LEONIDA_WINDOW_TAILS=1, LEONIDA_LOOSE_READ=1: copies of the title's memory cut on a
#   1 MiB grid, and their lookups under a read lock (the same frame rate).
# - LEONIDA_ALLOCATOR_TRIM=1, LEONIDA_KEEP_FREED=0: command allocators taken anew now and then, and freed card memory
#   given back (with the above, measured there as 21 GB of RAM in use down to
#   16-17 GB at the same frame rate; its windows in the card's memory need resizable BAR, which play-nvidia.ps1
#   already asks for on PCs under 48 GB of RAM).
# - The heat-haze pass left out, as another fork does by default: no haze over hot surfaces, less work
#   for the card, and none of its wrong motion inside characters.
#
# -NoWaterLight   the water's light passes (the CS_TransmissionVolumetrics family) left out too: darker, bluer water.
#                 another fork measured about 15 ms of the card a frame on a 32-lane card; on a 64-lane card such as the
#                 RX 580 they run without the 32-lane form's costs, so this is not on by default.
# -StreamBound    LEONIDA_STREAM_BOUND=1: vertex streams copied only up to the next texture (less card memory; a
#                 wrong guess shows as broken models: watch characters and vehicles).
# -Lowest         the lowest height of the dynamic resolution (default 540; 480 or 360 for the weakest cards).
# -Fsr            AMD FSR 3.1 makes the 1080-line picture in place of the title's upscaler (LEONIDA_UPSCALE=fsr, leonida-gpu's fsr/upscale.rs): the title renders a fixed -FsrFrom
#                 lines through its FidelityFX path and AMD's PC upscaler takes that dispatch. Needs AMD's signed
#                 amd_fidelityfx_upscaler_dx12.dll (FidelityFX SDK 2.x, signedbin) in -FidelityFxDir (default
#                 d3d12\amd-sdk\FidelityFX\bin, or LEONIDA_FIDELITYFX_DIR). Without it, the plain path as before.
#                 -FsrFrom        the render height FSR upscales from: 720 only (the title takes no other).
# -Skip           groups of passes left out (scripts\skip\README.md), by name
# and comma: default bvhskin,killfx,fog,spsetup (ray-tracing skinning, which no ray here uses; the death
#                 screen effect that came before that fork's GPU hangs; clouds and fog; and the screen probes' main
#                 ray setup pass: in a cell 307 ms a frame with fog and spsetup, 282 without, the room the same in
#                 pictures); 'balanced' is that fork's preset (also ground fog, cloud baking, far shadows, blood
#                 and hit particles); 'none' leaves every pass in.
#                 For the clouds and the haze outdoors back: -Skip bvhskin,killfx
# -NoLampShadows  adds the group lampskin to -Skip: characters and other skinned models cast no shadow in the lamps'
#                 maps (the sun's shadows stay). RX 580 timing run of 2026-12-07 in a cell: some 70 of the card's
#                 270 ms a frame. Not measured in a run of its own yet (Teste-SombrasEspelhoAB.cmd).
# -NoMirror       adds the group mirror to -Skip: mirrors show no characters or objects (same run: some 16 ms).
# -NoReflections  adds the groups mirror and mirrorall to -Skip: every MirrorReflection program, 703 of them, from
#                 OnyxLow's list (its "noreflex"; VIctory runtime, GPL-3). Mirrors show nothing of characters and objects.
# -Output WxH     the title's output size, 1280x720 or 1664x936 (off: 1080 lines on the Series S profile): the size
#                 written into its live settings where it applies them, and its check of what is left of the scanout
#                 buffers' pool jumped over (both LEONIDA_PATCH, from VIctory's resolution.rs, as OnyxLow runs at
#                 1280x720: 17-19 fps there on an RX 580). -Lowest stays a height: its scale is of this output. The UI
#                 keeps its own layout size (not measured here).
# -Peds P         pedestrians the title makes, in percent (100: off): its density read times P/100 (LEONIDA_PATCH, from
#                 OnyxLow). 0: none of its own; mission characters stay.
# -TrafficMetres M vehicles further than M metres go sooner (0: off; OnyxLow recommends 30): LEONIDA_PATCH, from OnyxLow.
# -TextureMax N   LEONIDA_TEXTURE_MAX: no side of a placed texture's host copy over N texels (0: off; OnyxLow's runtime
#                 1024 by default): its larger levels are left out. Less video memory and upload, blurrier near textures.
#                 -TitleHighest   the priority of the title's "highest" job threads (default -1, below normal: on six cores they held
# every core and the threads the frame waits for stalled; 'as-set' as the title
#                 sets them).
#                 -Patches        lower quality settings written into the title's code in memory (LEONIDA_PATCH; the files on disk
# are not touched, and nothing is written unless every patch finds the bytes it expects). Volumetrics 128, LOD scale 0.05, small objects culled
#                 at 3.5, vehicle LOD bias 1.5, and lower trees, water, reflections and terrain detail; 'lowest': also
#                 no sun shadows; 'none': the title's own settings.
#                 -Ram            LEONIDA_RAM_MB, a hard maximum for the process's working set (leonida-hle's ram_budget.rs): 'auto' keeps an eighth of the PC's RAM available (2 GB on 16 GB) by letting Windows
#                 take the pages used least out of the process; a number is a fixed maximum in MB; 'off' (default)
#                 none. Pages taken out come back with a soft fault, so watch for stutter.
# -WorkingSetMB   LEONIDA_WORKING_SET_MB, a soft minimum of the working set in MB: Windows trims the other processes
#                 first when RAM is short (kept 256 MB under -Ram's maximum). Off unless given. A trim under memory pressure keeps the last 64 MB of idle scratch chunks
#                 instead of freeing all of them and making them anew a frame later. Off unless given.
#                 -NoBvhBuild     LEONIDA_SKIP_BVH_BUILD=1: the title's own BVH builder (XboxBvhBuilder compute) is left out; with
# LEONIDA_BVH_MISS=1 (this tree's default without hardware rays) every ray misses and nothing reads
#                 what it builds. The GPU hung on an RX 580 right after it first ran, three runs of three. A test.
#                 -Dred          device-removed data for a GPU hang: 'light' (breadcrumbs: which list and command the card stopped at),
# 'full' (markers with a text per command: slower, and it uses much RAM), 'off' (default).
#                 -NoMeshEmulation  LEONIDA_MESH_EMULATE=0: the title's mesh draws are not drawn (a test: missing geometry expected).
#                 -NoEmuIndirect  LEONIDA_MESH_EMU_INDIRECT=0: the emulated mesh pipelines' indirect executions are dropped (a test).
# -NoEmuDraw      LEONIDA_MESH_EMU_DRAW=0: emulated mesh passes run their compute form but not their draw (a test:
#                 a hang that stays is the compute side's).
#                 -MeshOnePixel   LEONIDA_MESH_TEST=scissor: mesh draws (emulated ones too) run their shaders but rasterise one pixel
# (a test: a hang that goes away came from the pixels they cover).
#                 -LoopLimit N    LEONIDA_SHADER_LOOP_LIMIT=N: shader loops are left after N iterations (2^20 without it; a test: a hang
# that goes away came from loops run to the limit). Every shader is translated again on the first start.
# -Wave32Shared LEONIDA_WAVE32_SHARED=1: compute programs of several console waves of 32 run two to a host wave of 64
# instead of being refused (a test: TAA2U's resolve is one, and without it the world was black under the
#                 HUD; the picture may be wrong in places). Every shader is translated again on the first start.
# -Wave32Pairs  LEONIDA_WAVE32_PAIRS=1: the same programs run two console waves to a host wave of 64, but each keeps its
#                 wave operations to its own 32 lanes (lane numbers, lane masks, first lane, wave sums), as on the console.
#                 Every shader is translated again on the first start.
# -LodScale S     LEONIDA_LOD_SCALE (0.05 to 1; off here, which leaves -Patches low's 0.05, 97 m): the distance detailed
#                 models reach, S * 950 + 50 m, kept so for the run.
# -LodMetres M    LEONIDA_LOD_METRES (off here, 10 to 1000): that distance in metres directly, also under the 97 m the
#                 scale reaches (50: cut at 50 m). Lower-detail models and their pop come nearer.
# -SmallCull T    LEONIDA_SMALL_CULL (0.25 to 16; off here, which leaves -Patches low's 3.5; the title ships 1.0): small
#                 objects culled sooner.
# -VehicleLodBias B LEONIDA_VEHICLE_LOD_BIAS (-2 to 4; off here, which leaves -Patches low's 1.5; the title ships 0.0):
#                 lower vehicle models.
# -HeapFirstLane  LEONIDA_HEAP_FIRST_LANE=1 (a test, after larp-amd): pixel programs read a descriptor index that is the
#                 same in every lane as one value for the wave before using it (AMD's driver then need not loop over
#                 the lanes; on RDNA 2 it fixed lost devices). Every pixel shader is translated again on the first start.
# -MeshVsSkip     LEONIDA_MESH_EMU_VS_SKIP=1 (a test): the vertex shader that draws an emulated mesh program reads a
#                 corner's data only when its triangle is drawn; the culled ones (most of the 128 slots of a small
#                 group) end at once. Every emulated mesh program's vertex shader is translated again.
# -ResidencyPriority LEONIDA_RESIDENCY_PRIORITY=1 (a test, after larp's residency.rs): when the card's memory is
#                 full, Windows evicts read-only textures and staging memory before render targets, depth and what
#                 shaders write. The 8 GB card is full in the world (7.4 GB of a 7.4 GB budget, 2026-12-06).
# -MeshIndexed    LEONIDA_MESH_EMU_INDEXED=1 (a test): the emulated mesh programs also write an index buffer, and those
#                 whose pixel shader needs nothing per triangle are drawn indexed: the vertex shader runs once a vertex
#                 instead of three times a triangle slot. Every emulated mesh program is translated again.
# -ShaderWaitMs N LEONIDA_PIPELINE_WAIT_MS (a test; 10000 here, from play-nvidia.ps1): how long a frame waits, over all
#                 threads, for shaders being made before drawing without them. 8 (larp-amd's): fewer hitches when new
#                 things come into view, which then show up a moment later. Each shader is waited for once at most.
# -AbDetail W     LEONIDA_DETAIL_AB (lod, lod10 or cull; a test): every 20 s the setting swaps between its ends, said in
#                 the log ('detail A/B: now'): lod is the detail distance at 50 m and 1000 m, lod10 at 50 m and 10 m, cull
#                 the small-object threshold at 1 and 16 (no draws fewer on the RX 580, 11 Dec). Stand still: the draws
#                 per frame of the log's lines on each side tell what it is worth there.
# -InPlace        LEONIDA_INPLACE=1: windows of title memory outside buffers are given to the card as the title's own memory
#                 instead of copies in memory shared with the card (experimental: less RAM; their pages stay locked in it).
# -TrimS N        LEONIDA_ALLOCATOR_TRIM_S=N: command allocators (and idle host lists) older than N seconds are taken anew
#                 (30 without it; 5 the least). An allocator keeps the memory of the most its list ever recorded.
# -CardWindowsMB  LEONIDA_CARD_WINDOWS_MB (3072 here, 0 turns it off): windows of title memory outside buffers get a
#                 side in the card's memory, and their CPU side is then plain memory (LEONIDA_WINDOWS_PLAIN), out of the
#                 half of the PC's memory the card may share. On 16 GB that half ran out at the world's first frames.
# -ReserveCard N  LEONIDA_CARD_RESERVE_BUDGETS (1 here, 0 turns it off): the card's room for those windows is kept from
#                 the textures, and windows go to the card up to 97 hundredths of its budget instead of 80. Without it
# the textures filled the card and 3.7 GB of windows stayed in the shared half (2026-12-03).
#                 -IdleShed N    LEONIDA_IDLE_SHED (1 here, 0 turns it off): host lists that have run and wait in the pool take new
# command allocators and let the old ones go. On the RX 580 each allocator that recorded holds 1 MB or
#                 more of the shared half until it ends, and about 2,600 of them were alive.
#                 -Measure        Where a frame's time goes (a diagnostics run: do not read its frame rate): LEONIDA_TIMELINE writes three
# timelines of 3 frames at -MeasureAt, +60 and +120 seconds, LEONIDA_CARD_SPANS=1 logs the card's own
#                 time on our submissions (LEONIDA_OWN_STAMPS=1: on our own lists in them; LEONIDA_INDIRECT_RUNS=1: the runs of mesh executions), and LEONIDA_PROFILE samples the runtime's threads (never the title's:
#                 findings.md) every 10 ms from +150 to +270 s. The files go to the log folder as measure-<time>*.
# -MeasureAt S    Seconds after the start of the first timeline (330 here): the world should be on screen by then.
#                 -MeshPasses N   LEONIDA_MESH_EMU_PASSES=N (1 here, 0 leaves the runtime's 4; 1 to 16): passes of an indirect execution of an emulated mesh
#                 pipeline. Each pass costs two binds and two waits on the card even when empty, and a timing run on
# the RX 580 had those executions at 210-300 ms of a 330-440 ms frame for 5,000-12,000 groups in all
#                 (the largest record 174 groups): one pass holds that, and took the frame from about 400 to 230 ms
#                 (median, standing; 2026-12-03). Groups past what the passes hold are cut.
#                 -CardTiming     LEONIDA_GPU_TIMING=1 with LEONIDA_D3D12_DRED=1 (docs/measuring_fps.md: the launcher's DRED is not
# enough): every command between two GPU timestamps, and the log lists the card's time by command and
# the heaviest kinds. Each list is then submitted on its own: much slower, and DRED takes more memory.
#                 -AbRtResolve    what the ray-tracing resolve passes cost the card, in one run: every 10 s (LEONIDA_AB) the next phase
#                 leaves out, or runs again, the 1,000 CS_RaytracingResolve and 34 traced-shadow programs of
#                 rt_off_hashes.txt (LEONIDA_SKIP_TRY_A). They run by default (every ray a miss: left out, foliage in
#                 shade and blinds showed magenta blocks). RX 580, standing at 5,000 draws (2026-12-03): the card busy
# 295.0 ms a frame without them against 300.4 with them, 6 phases each. Same as -AbSkip rt.
#                 -AbSkip         the same for up to three sets at once, by comma, each its own switch (LEONIDA_SKIP_TRY_A, _B, _C: every
#                 combination comes in turn, 10 s each): a group of scripts\skip, 'rt' (rt_off_hashes.txt) or one
# 16-digit shader hash. The log's "A/B phase" lines give each phase's frame and the card's busy time.
#                 -AbOnePixel     one more switch by turns (LEONIDA_EXP_MESH_ONE_PIXEL): every mesh draw runs its programs but
#                 draws one pixel. With -AbSkip it tells what a set costs in its vertices against its pixels.
#                 -AbIndexed      -MeshIndexed by turns in one run: the indexed pipelines are made in both forms and every 10 s
#                 drawn indexed or plain (LEONIDA_EXP_MESH_NOT_INDEXED on: plain). The compute form writes its indices in
#                 both phases, so the plain ones pay those writes too: a gain seen is if anything a little low.
# -MeshJoin       LEONIDA_MESH_EMU_RUNS=1 with LEONIDA_MESH_EMU_JOIN=1 (a test, after victory-rx580's indirect window):
#                 the emulated mesh executions that follow one another are recorded as runs, and each run's converters
#                 go as one dispatch instead of one each (some 2,900 a frame). Needs -MeshPasses 1, no -MeshIndexed.
#                 -AbJoin         the same by turns in one run: runs always, their converters joined and one by one every 10 s.
#                 -AbThreads N    of the 6 threads that translate the title's lists (LEONIDA_THIN_THREADS), the last N sleep in
#                 turns of 10 s (LEONIDA_THIN_PARK, LEONIDA_THIN_PARK_N; 1 to 5). On the i5-9400F (6 cores, no SMT) the
#                 process ran ~1.4 s of CPU a 155 ms frame and the card idled 30-38 ms a frame waiting for the title
#                 (2026-12-10): fewer threads of ours may leave the title's own threads a core.
# -PresentsAhead N  at most N frames of ours unfinished on the card when a present returns (LEONIDA_PRESENTS_AHEAD,
#                 1 to 3; 0: as before, the swap chain's own ~3). For latency where the card is the wall: each frame
#                 waiting there is a whole frame of the card's late (~135 ms on the RX 580 standing, 11 Dec). 2 keeps
#                 the card fed; 1 runs the card and the title one after the other (slower).
#                 -AbPresents     the same by turns of 10 s (at -PresentsAhead's number, 2 if 0): what it costs in fps.
#                 The log's "presents of ours unfinished on the card" line says how many were in the air.
# -NoHeatHaze     no heat shimmer (LEONIDA_HEAT_HAZE=0): the early composite and the in-scattering programs take
#                 their own no-haze path; the sky and the atmosphere stay. Ported from VODKA (16 Dec).
# -NoDepthOfField no depth of field blur, everything in focus (LEONIDA_DEPTH_OF_FIELD=0; VODKA).
# -NoDarkEdges    the screen gradient behind the dark top, bottom and sides left out (LEONIDA_DARK_EDGES=0; VODKA
#                 says partial: if square blocks show, leave it on). The vignette is -Patches' (LEONIDA_VIGNETTE=0
#                 is the translator's own, through -More).
#                 The three change only the programs they find, translated again at the first start with them.
# -MipBias X      X added to the LOD bias of the title's samplers (LEONIDA_MIP_BIAS; VODKA): 1 reads textures a
#                 level smaller, less memory traffic for the RX 580, blurrier; 0.5 half of that. Shadows and point
#                 samplers are kept, and the shaders' immediate samplers too. The log says how many changed.
# -ShadowMesh P   the emulated mesh draws into far shadow cascades left out (LEONIDA_SKIP_SHADOW_MESH; Vodka
#                 Legacy): 'far' keeps the first two cascades, 'keep=N' the first N, 'all' none, 'off' every one. A
#                 depth-only pass into a square viewport counts as a cascade (its array slice, or its tile in the
#                 atlas). The shadows of meshes far off go; the plain draws' stay. The log counts what was left out.
#                 -AbShadowMesh   the same by turns of 10 s in one run (LEONIDA_EXP_SHADOW_MESH; -ShadowMesh's policy, 'far'
#                 if none): what the far cascades' mesh draws cost.
# -MeshDepthOnly  emulated mesh pipelines without a pixel program or render target (shadow maps, depth passes) take
#                 the mesh program's depth-only compute form (LEONIDA_MESH_DEPTH_ONLY=1; after Vodka Legacy's depth
#                 packing): each vertex's position alone in the output buffer, read back alone. The log's "host mesh
#                 pipeline, emulated" lines say depth_only=true for those. Translated again at the first start.
# -Record         records one frame for `leonida replay` (docs/replay.md; LEONIDA_RECORD) into
#                 %LOCALAPPDATA%\Leonida\captures\capture-<n>: when the file captures\go appears
#                 (rx580\Gravar-Agora.cmd makes it), or -RecordAt seconds after the start. ~9 GB; the game stands
#                 still some seconds while it copies the card's memory. "frame recorder: the frame is captured" in
#                 the log, or failed.txt in the folder.
#                 A timing test: the picture is wrong in the phases that leave something out.
#                 All of it is a starting point, not a measurement on an RX 580: compare with the F3 panel.
param(
    [string]$Skip = 'bvhskin,killfx,fog,spsetup',
    [ValidateSet('-2', '-1', '0', '1', 'as-set')][string]$TitleHighest = '-1',
    [ValidateSet('low', 'lowest', 'none')][string]$Patches = 'low',
    [ValidatePattern('^(off|auto|[0-9]+)$')][string]$Ram = 'off',
    [ValidateRange(0, 65536)][int]$WorkingSetMB = 0,
    [switch]$ScratchFloor,
    [switch]$NoBvhBuild,
    [ValidateSet('off', 'light', 'full')][string]$Dred = 'off',
    [switch]$NoMeshEmulation,
    [switch]$NoEmuIndirect,
    [switch]$NoEmuDraw,
    [switch]$MeshOnePixel,
    [int]$LoopLimit = 0,
    [switch]$Wave32Shared,
    [switch]$Wave32Pairs,
    [switch]$InPlace,
    [string]$LodScale = 'off',
    [string]$LodMetres = 'off',
    [string]$SmallCull = 'off',
    [string]$VehicleLodBias = 'off',
    [ValidateSet('', 'lod', 'lod10', 'cull')][string]$AbDetail = '',
    [switch]$HeapFirstLane,
    [switch]$MeshVsSkip,
    [switch]$MeshIndexed,
    [switch]$ResidencyPriority,
    [int]$ShaderWaitMs = -1,
    [int]$TrimS = 0,
    [int]$CardWindowsMB = 3072,
    [int]$ReserveCard = 1,
    [int]$IdleShed = 1,
    [switch]$Measure,
    [ValidateRange(30, 3600)][int]$MeasureAt = 330,
    [switch]$CardTiming,
    [switch]$AbRtResolve,
    [string]$AbSkip,
    [switch]$AbOnePixel,
    [switch]$AbIndexed,
    [switch]$MeshJoin,
    [switch]$AbJoin,
    [ValidateRange(0, 5)][int]$AbThreads = 0,
    [ValidateRange(0, 3)][int]$PresentsAhead = 0,
    [switch]$AbPresents,
    [switch]$Record,
    [ValidateRange(0, 3600)][int]$RecordAt = 0,
    [ValidatePattern('^(|off|far|all|keep=[0-9])$')][string]$ShadowMesh = '',
    [switch]$AbShadowMesh,
    [switch]$MeshDepthOnly,
    [switch]$NoHeatHaze,
    [switch]$NoDepthOfField,
    [switch]$NoDarkEdges,
    [ValidatePattern('^(-?[0-9]+(\.[0-9]+)?)?$')][string]$MipBias = '',
    [switch]$NoLampShadows,
    [switch]$NoMirror,
    [switch]$NoReflections,
    [ValidateSet('', '1280x720', '1664x936')][string]$Output = '',
    [ValidateRange(0, 100)][int]$Peds = 100,
    [ValidateRange(0, 1000)][int]$TrafficMetres = 0,
    [ValidateRange(0, 16384)][int]$TextureMax = 0,
    [ValidateRange(0, 16)][int]$MeshPasses = 1,
    [switch]$NoWaterLight,
    [switch]$StreamBound,
    [ValidateSet('1080', '720', '540', '480', '360')][string]$Lowest = '540',
    [switch]$Fsr,
    # Only 720: the title's FidelityFX path takes a render size of 1280x720 (or 1920x1080) and nothing else; 540
    # ended the title (its own words: "maxRenderSize must be 1280x720", then a division by zero).
    [ValidateSet('720')][string]$FsrFrom = '720',
    [string]$FidelityFxDir,
    [hashtable]$More = @{}
)
$weak = @{
    LEONIDA_WINDOW_KB = '1024'
    LEONIDA_WINDOW_TAILS = '1'
    LEONIDA_LOOSE_READ = '1'
    LEONIDA_ALLOCATOR_TRIM = '1'
    LEONIDA_KEEP_FREED = '0'
    LEONIDA_SKIP_PIPELINES = '731a39171b568298'
}
if ($StreamBound) { $weak.LEONIDA_STREAM_BOUND = '1' }
if ($TitleHighest -ne 'as-set') { $weak.LEONIDA_TITLE_HIGHEST = $TitleHighest }
if ($Ram -ne 'off') { $weak.LEONIDA_RAM_MB = $Ram }
if ($WorkingSetMB -gt 0) { $weak.LEONIDA_WORKING_SET_MB = "$WorkingSetMB" }
if ($ScratchFloor) { $weak.LEONIDA_SCRATCH_FLOOR = '1' }
if ($NoBvhBuild) { $weak.LEONIDA_SKIP_BVH_BUILD = '1' }
if ($Dred -ne 'off') { $weak.LEONIDA_D3D12_DRED = @{ light = 'light'; full = '1' }[$Dred] }
if ($NoMeshEmulation) { $weak.LEONIDA_MESH_EMULATE = '0' }
if ($NoEmuIndirect) { $weak.LEONIDA_MESH_EMU_INDIRECT = '0' }
if ($NoEmuDraw) { $weak.LEONIDA_MESH_EMU_DRAW = '0' }
if ($MeshOnePixel) { $weak.LEONIDA_MESH_TEST = 'scissor' }
if ($LoopLimit -gt 0) { $weak.LEONIDA_SHADER_LOOP_LIMIT = "$LoopLimit" }
if ($Wave32Shared) { $weak.LEONIDA_WAVE32_SHARED = '1' }
if ($Wave32Pairs) { $weak.LEONIDA_WAVE32_PAIRS = '1' }
if ($InPlace) { $weak.LEONIDA_INPLACE = '1' }
foreach ($lod in @(@('LEONIDA_LOD_SCALE', $LodScale), @('LEONIDA_LOD_METRES', $LodMetres), @('LEONIDA_SMALL_CULL', $SmallCull),
        @('LEONIDA_VEHICLE_LOD_BIAS', $VehicleLodBias))) {
    if ($lod[1] -and $lod[1] -ne 'off') { $weak[$lod[0]] = $lod[1] }
}
if ($AbDetail) { $weak.LEONIDA_DETAIL_AB = $AbDetail }
if ($HeapFirstLane) { $weak.LEONIDA_HEAP_FIRST_LANE = '1' }
if ($MeshVsSkip) { $weak.LEONIDA_MESH_EMU_VS_SKIP = '1' }
if ($MeshIndexed) { $weak.LEONIDA_MESH_EMU_INDEXED = '1' }
if ($ResidencyPriority) { $weak.LEONIDA_RESIDENCY_PRIORITY = '1' }
if ($ShaderWaitMs -ge 0) { $weak.LEONIDA_PIPELINE_WAIT_MS = "$ShaderWaitMs" }
if ($TrimS -gt 0) { $weak.LEONIDA_ALLOCATOR_TRIM_S = "$TrimS" }
if ($CardWindowsMB -gt 0) { $weak.LEONIDA_CARD_WINDOWS_MB = "$CardWindowsMB" }
if ($ReserveCard -gt 0) { $weak.LEONIDA_CARD_RESERVE_BUDGETS = '1' }
if ($IdleShed -gt 0) { $weak.LEONIDA_IDLE_SHED = '1' }
if ($MeshPasses -gt 0) { $weak.LEONIDA_MESH_EMU_PASSES = "$MeshPasses" }
if ($CardTiming) {
    $weak.LEONIDA_GPU_TIMING = '1'
    $weak.LEONIDA_D3D12_DRED = '1'
    $weak.LEONIDA_GPU_TIMING_KINDS = '60'
}
if ($AbRtResolve) { $AbSkip = 'rt' }
if ($AbSkip) {
    $sets = @($AbSkip -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
    if ($sets.Count -gt 3) { Write-Host '-AbSkip: three sets at most'; return }
    $names = @()
    for ($n = 0; $n -lt $sets.Count; $n++) {
        $set = $sets[$n]
        if ($set -match '^[0-9a-fA-F]{16}$') {
            $hashes = $set
        } else {
            $file = if ($set -eq 'rt') { Join-Path $PSScriptRoot 'rt_off_hashes.txt' } else { Join-Path $PSScriptRoot "skip\$set.txt" }
            if (-not (Test-Path $file)) { Write-Host "-AbSkip: no set '$set' (a group of scripts\skip\README.md, 'rt' or a hash)"; return }
            $hashes = ((Get-Content $file) -replace '#.*$', '' -split '[,\s]+' | Where-Object { $_ }) -join ','
        }
        $name = 'LEONIDA_SKIP_TRY_' + [char](65 + $n)
        $weak[$name] = $hashes
        $names += $name
    }
    $weak.LEONIDA_AB = '10,' + ($names -join ',')
    Write-Host "-AbSkip: $($sets -join ', ') go out and back in turns of 10 s ($($names -join ', ')); the picture is wrong while one is out"
}
if ($AbOnePixel) {
    $weak.LEONIDA_AB = if ($weak.LEONIDA_AB) { $weak.LEONIDA_AB + ',LEONIDA_EXP_MESH_ONE_PIXEL' } else { '10,LEONIDA_EXP_MESH_ONE_PIXEL' }
    Write-Host '-AbOnePixel: the mesh draws draw one pixel in turns of 10 s (LEONIDA_EXP_MESH_ONE_PIXEL); the picture is wrong then'
}
if ($AbIndexed) {
    $weak.LEONIDA_MESH_EMU_INDEXED = '1'
    $weak.LEONIDA_AB = if ($weak.LEONIDA_AB) { $weak.LEONIDA_AB + ',LEONIDA_EXP_MESH_NOT_INDEXED' } else { '10,LEONIDA_EXP_MESH_NOT_INDEXED' }
    Write-Host '-AbIndexed: the emulated mesh draws go indexed and plain in turns of 10 s (LEONIDA_EXP_MESH_NOT_INDEXED on: plain)'
}
if ($MeshJoin -or $AbJoin) {
    if ($MeshIndexed -or $AbIndexed -or $MeshPasses -ne 1) { Write-Host '-MeshJoin/-AbJoin: runs need -MeshPasses 1 and no -MeshIndexed/-AbIndexed'; return }
    $weak.LEONIDA_MESH_EMU_RUNS = '1'
    if ($MeshJoin) { $weak.LEONIDA_MESH_EMU_JOIN = '1' }
}
if ($AbJoin) {
    $weak.LEONIDA_AB = if ($weak.LEONIDA_AB) { $weak.LEONIDA_AB + ',LEONIDA_MESH_EMU_JOIN' } else { '10,LEONIDA_MESH_EMU_JOIN' }
    Write-Host '-AbJoin: the converters of each run of emulated mesh executions go as one dispatch and one by one in turns of 10 s (LEONIDA_MESH_EMU_JOIN)'
}
if ($AbThreads -gt 0) {
    $weak.LEONIDA_THIN_PARK_N = "$AbThreads"
    $weak.LEONIDA_AB = if ($weak.LEONIDA_AB) { $weak.LEONIDA_AB + ',LEONIDA_THIN_PARK' } else { '10,LEONIDA_THIN_PARK' }
    Write-Host "-AbThreads: $AbThreads of the 6 list threads sleep in turns of 10 s (LEONIDA_THIN_PARK)"
}
if ($PresentsAhead -gt 0) { $weak.LEONIDA_PRESENTS_AHEAD = "$PresentsAhead" }
if ($AbPresents) {
    $weak.LEONIDA_AB = if ($weak.LEONIDA_AB) { $weak.LEONIDA_AB + ',LEONIDA_PRESENTS_AHEAD' } else { '10,LEONIDA_PRESENTS_AHEAD' }
    $held = if ($PresentsAhead -gt 0) { $PresentsAhead } else { 2 }
    Write-Host "-AbPresents: at most $held frames of ours on the card, and no hold, in turns of 10 s (LEONIDA_PRESENTS_AHEAD)"
}
if ($Record) {
    $captures = Join-Path $env:LOCALAPPDATA 'Leonida\captures'
    New-Item -ItemType Directory -Force $captures | Out-Null
    # (a go file left from an earlier run would start the capture at once)
    Remove-Item (Join-Path $captures 'go') -ErrorAction SilentlyContinue
    $weak.LEONIDA_RECORD = $captures
    if ($RecordAt -gt 0) { $weak.LEONIDA_RECORD_AT = "$RecordAt" }
    $when = if ($RecordAt -gt 0) { "$RecordAt s after the start" } else { 'when Gravar-Agora.cmd makes the go file' }
    Write-Host "-Record: one frame recorded into $captures, $when (LEONIDA_RECORD)"
}
if ($ShadowMesh) {
    $weak.LEONIDA_SKIP_SHADOW_MESH = $ShadowMesh
    Write-Host "-ShadowMesh: $ShadowMesh (LEONIDA_SKIP_SHADOW_MESH): mesh draws into far shadow cascades left out"
}
if ($AbShadowMesh) {
    $weak.LEONIDA_AB = if ($weak.LEONIDA_AB) { $weak.LEONIDA_AB + ',LEONIDA_EXP_SHADOW_MESH' } else { '10,LEONIDA_EXP_SHADOW_MESH' }
    Write-Host '-AbShadowMesh: the far shadow cascades lose their mesh draws in turns of 10 s (LEONIDA_EXP_SHADOW_MESH on: left out)'
}
if ($MeshDepthOnly) {
    $weak.LEONIDA_MESH_DEPTH_ONLY = '1'
    Write-Host '-MeshDepthOnly: depth-only mesh passes write and read the positions alone (LEONIDA_MESH_DEPTH_ONLY)'
}
if ($NoHeatHaze) { $weak.LEONIDA_HEAT_HAZE = '0' }
if ($NoDepthOfField) { $weak.LEONIDA_DEPTH_OF_FIELD = '0' }
if ($NoDarkEdges) { $weak.LEONIDA_DARK_EDGES = '0' }
if ($MipBias -and $MipBias -ne '0') {
    $weak.LEONIDA_MIP_BIAS = $MipBias
    Write-Host "-MipBias: $MipBias on the LOD bias of the title's samplers (LEONIDA_MIP_BIAS)"
}
if ($Measure) {
    $logs = Join-Path $env:LOCALAPPDATA 'Leonida\logs'
    New-Item -ItemType Directory -Force $logs | Out-Null
    $out = Join-Path $logs ('measure-' + (Get-Date -Format 'MMdd-HHmmss'))
    $weak.LEONIDA_TIMELINE = "$MeasureAt+$($MeasureAt + 60)+$($MeasureAt + 120),3,$out-timeline.json"
    $weak.LEONIDA_CARD_SPANS = '1'
    $weak.LEONIDA_OWN_STAMPS = '1'
    $weak.LEONIDA_INDIRECT_RUNS = '1'
    $weak.LEONIDA_PROFILE = "$($MeasureAt + 150),$($MeasureAt + 270),10,$out-profile.txt"
    $weak.LEONIDA_PROFILE_ONLY = 'leonida-submit,leonida-list,leonida-heap-sync,leonida-relay,leonida-land,leonida-records'
    Write-Host "-Measure: stay in the world until $([math]::Ceiling(($MeasureAt + 290) / 60)) minutes after the start; files: $out-*"
}
if ($Skip -eq 'balanced') { $Skip = 'bvhskin,killfx,fog,spsetup,fogvol,cloudbake,farshadow,bloodcut,blooddecal,ptfxhit' }
if ($NoLampShadows -or $NoMirror -or $NoReflections) {
    if ($Skip -eq 'none') { $Skip = '' }
    if ($NoLampShadows) { $Skip = ($Skip, 'lampskin' | Where-Object { $_ }) -join ',' }
    if ($NoMirror -or $NoReflections) { $Skip = ($Skip, 'mirror' | Where-Object { $_ }) -join ',' }
    if ($NoReflections) { $Skip = ($Skip, 'mirrorall' | Where-Object { $_ }) -join ',' }
}
if ($Skip -and $Skip -ne 'none') {
    $files = foreach ($group in $Skip -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ }) {
        $file = Join-Path $PSScriptRoot "skip\$group.txt"
        if (Test-Path $file) { $file } else { Write-Host "-Skip: no group '$group' (scripts\skip\README.md lists them)"; return }
    }
    $weak.LEONIDA_SKIP_FILE = $files -join ';'
}
if ($TextureMax -gt 0) { $weak.LEONIDA_TEXTURE_MAX = "$TextureMax" }
$patch = @()
if ($Patches -ne 'none') {
    # rva=new:expected (1.0.2.1). The first one is set, which notes no reason for it.
    $patch += @(
        '0x28d0d60=31c0c3:ffc9f7c1f7ffffff0f94c0c3',
        # volumetrics 128, LOD scale 0.05, small object cull 3.5, vehicle LOD bias 1.5
        '0x1c9bea0=31c085c9b980000000c605c48b8b0601909090c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3:31c085c9b980000000c605c48b8b06010f9fc0c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3',
        '0x224360a=b8cdcc4c3d8905ebabf107c5f96ec090:c5fa1086d4000000c5fa1105e6abf107',
        '0x2243651=c705f161600400006040909090909090:c5fa10860c010000c5fa1105eb616004',
        '0x2243720=c70526d1d9060000c03f909090:c5fa108684010000e813bcca03',
        '0x1df504d=c5f81105af913608:c5f81105ab913608',
        # trees, water, reflections, terrain detail
        '0x22436ff=31c990909090:8b8e78010000',
        '0x2243715=31c990909090:8b8e78010000',
        '0x22436e9=31c990909090:8a8e7c010000',
        '0x224370a=31c990909090:8b8e80010000',
        '0x2243738=31c931d29090909090909090:8b8e800000008b96b8000000',
        '0x224375c=31c990909090:8b8e6c010000',
        '0x2243751=31c990909090:8b8ea8000000',
        '0x22436c7=31c990909090:8b8e94010000',
        '0x22436d5=31c990909090:8b8e90010000',
        '0x2243602=31c990:8b4e74',
        '0x5702764=39c09090:83797400',
        '0x5b830cf=b80001000090894604b89000000090894608:8b87a00100008946048b87a4010000894608',
        '0x5b83101=31c990909090:8b8fbc010000',
        '0x2243767=31c931d29090909090:8b4e608b96d0000000',
        '0x224361f=31c931d29090909090:8b4e708b9628010000',
        '0x2243639=31c090909090:8b86b0000000',
        '0x1a66060=41b90100000090:448b8f8c010000',
        '0x45f48b=9090909090909090:c5fa5f05457ab605'
    )
    if ($Patches -eq 'lowest') {
        # no sun shadows
        $patch += @(
            '0x5705b63=c705cb72dd0200000000:c705cb72dd0204000000',
            '0x97dc50=b90000000083f800:b90400000083f804',
            '0xcc146b=c70000004842:c7003d8d3043',
            '0x1ce8bb7=be0002000083fa03eb0d:be0004000083fa03770d',
            '0x5ad0b19=31c090909090:8b805c010000',
            '0x22436f4=31c990909090:8b8e54010000',
            '0x5ad0a73=31c990909090:8a8e50010000',
            '0x5ad0a87=31c090909090:8a8659010000',
            '0x5ad0a66=c5f857c090909090:c5fa1086bc000000',
            '0x5ad09fd=c5f857c090909090:c5fa1086c4010000',
            '0xcc1a8c=31c990:8b4868',
            '0x2243775=31c99090909090:837e68030f9dc1'
        )
    }
}
# Little-endian hex of a 32-bit float or integer, as the patches hold them.
function Get-LeHex($value) { ([BitConverter]::GetBytes($value) | ForEach-Object { $_.ToString('x2') }) -join '' }
if ($Output) {
    # VIctory's resolution.rs (OnyxLow): +0x224352b writes the size into the live settings (+0x204/+0x208) and hands
    # it to the screen size setter (+0x2478130), +0xd8c3a0 when the height changed; +0x247af25's int3 for a scanout
    # pool not used up but for 2 MB is jumped over. The title's own mode list has both sizes.
    $w, $h = $Output -split 'x' | ForEach-Object { [uint32]$_ }
    $patch += @(
        ('0x224352b=b8' + (Get-LeHex $w) + '898604020000bf' + (Get-LeHex $h) +
            '89be080200008b2d8903700889c189fae8e04b230039fd7414b101e8458eb4feeb0bcccccccccccccccccccccc' +
            ':8b0d9b0370088b860402000039c1750d8b9608020000e8ea4b2300eb208bbe080200008b2d7c03700889c189fae8d34b230039fd7407b101e8388eb4fe'),
        '0x247af25=483dffff1f00eb01:483dffff1f007601cc'
    )
    # -Lowest is a height of this output, not of the 1080 lines play-nvidia.ps1 counts it of.
    if (-not $Fsr) { $weak.LEONIDA_RENDER_SCALE_MIN = ([math]::Min([double]1, [double]$Lowest / $h)).ToString('0.####', [Globalization.CultureInfo]::InvariantCulture) }
}
if ($Peds -lt 100) {
    # OnyxLow: the density getter at +0x4ed4f00 (a load times a scale, then ret and padding) times one more constant
    # after its ret.
    $patch += '0x4ed4f00=c5fa10057809f001c5fa59056009f001c5fa590504000000c3909090' + (Get-LeHex ([single]($Peds / 100))) +
        ':c5fa10057809f001c5fa59056009f001c3' + ('cc' * 15)
}
if ($TrafficMetres -gt 0) {
    # OnyxLow: the squared distance vehicles are kept to, a constant in padding at +0x55e6b15 (one step over M*M), and
    # the load at +0x31130c1 pointed at it.
    $bits = [BitConverter]::ToInt32([BitConverter]::GetBytes([single]($TrafficMetres * $TrafficMetres)), 0) + 1
    $patch += @(('0x55e6b15=' + (Get-LeHex ([int32]$bits)) + ':cccccccc'), '0x31130c1=c57a101d4c3a4d02:c57a101dd77d0403')
}
if ($patch) { $weak.LEONIDA_PATCH = $patch -join ',' }
# (play-nvidia.ps1 reads this one from the environment, and keeps it for the restart from F1.)
if ($NoWaterLight) { $env:LEONIDA_WATER_TRANSMISSION = '0' }
if ($Fsr) {
    if (-not $FidelityFxDir) { $FidelityFxDir = $env:LEONIDA_FIDELITYFX_DIR }
    if (-not $FidelityFxDir) { $FidelityFxDir = Join-Path (Split-Path $PSScriptRoot -Parent) 'amd-sdk\FidelityFX\bin' }
    if (Test-Path (Join-Path $FidelityFxDir 'amd_fidelityfx_upscaler_dx12.dll')) {
        # The title's FidelityFX path (not its own upscaler), at a fixed scale of the 1080-line output (one of the
        # scales the loader has FSR constants for: hooks.rs), with its dispatch taken by AMD's PC FSR 3.1.
        $weak.LEONIDA_UPSCALE = 'fsr'
        $weak.LEONIDA_OWN_UPSCALER = '0'
        $weak.LEONIDA_RENDER_SCALE = @{ '720' = '0.6667'; '648' = '0.6'; '540' = '0.5'; '432' = '0.4'; '360' = '0.3333' }[$FsrFrom]
        $weak.LEONIDA_FIDELITYFX_DIR = (Resolve-Path $FidelityFxDir).Path
    } else {
        Write-Host "-Fsr needs AMD's amd_fidelityfx_upscaler_dx12.dll (FidelityFX SDK 2.x, signedbin) in $FidelityFxDir"
        Write-Host '(or -FidelityFxDir <folder>): FSR left off, the title upscales by itself.'
        $Fsr = $false
    }
}
# A setting given with -More wins over this script's.
foreach ($k in $More.Keys) { $weak[$k] = $More[$k] }
if ($Fsr) {
    # No -Lowest: that is the title's own upscaler with its dynamic resolution, which never calls FidelityFX.
    & "$PSScriptRoot\play-nvidia.ps1" -More $weak @args
} else {
    & "$PSScriptRoot\play-nvidia.ps1" -Lowest $Lowest -More $weak @args
}
