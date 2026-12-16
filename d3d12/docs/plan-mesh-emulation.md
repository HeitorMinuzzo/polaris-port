# polaris-port: plan for the emulated mesh executions' cost (2026-12-06)

Where the frame goes on an RX 580 now, what was tried against the emulated mesh executions, and what to do next.
Steps 2 and 3 are code behind switches, off by default; each waits for a run that says whether it is worth keeping.

## Where the frame stands

From the five play runs of 2026-12-04 (`-Wave32Shared`, walking through the prison):

- **The card is still the wall.** The log's "card's clock per frame" line says the card is 85 to 100% busy in most
  of the run (5 to 25 ms a frame idle), the frame 130 to 190 ms (5 to 7.7 frames a second in the steady part).
  The submitting thread's preparing is 55 to 75 ms of it, done while the card works.
- **Emulated mesh executions: about 2,900 a frame** (median; 200 to 5,900 by view), about **10,000 groups a frame**
  in all: 3 to 4 groups an execution, the largest 212.
- On 2026-12-03 a timing run (`-CardTiming`) gave 26 to 42 us of the card an execution after the converter and
  the commands without root constants. At 2,900 a frame that is **75 to 120 ms of a 150 ms frame**: still most of it.

## What was tried, and what it says

| Try | Result | What it says |
|---|---|---|
| One pass an execution (`-MeshPasses 1`) | 382-413 -> 226-241 ms a frame | Empty passes cost as much as full ones |
| Commands without root constants, converter of 64 threads | 42 -> 15.8 us an execution on the bench | The driver building commands on the card was most of it |
| Waits only where the list wrote (`LEONIDA_MESH_EMU_WAIT_ALWAYS=0`) | not measured alone | |
| Runs recorded phase by phase (`LEONIDA_MESH_EMU_RUNS=1`): all converters, one barrier, all compute forms, one barrier, all draws | 192 vs 188 ms (no change) | **The barriers between executions are not the cost** |

On the bench an execution is 15.8 us (converter and barriers 6.5, dispatch and draw 8.8); in the game 26 to 42.
What the game adds is the work itself: the compute form (the console's mesh program, 128 lanes a group) and the
draw. So "joining the draws" in the sense of fewer barriers or fewer commands has little left to win: the runs
already gave the card everything at once, and the frame did not move.

## What a group's draw costs, and the one large waste in sight

An emulated mesh group is drawn as an instance of `3 * max_primitives` vertices, not indexed
(`indirect::mesh_emu`, `emit::lower::mesh_emu_vs_for`):

- every group runs `3 * 128 = 384` vertex shader invocations, whatever its real counts (a meshlet is often about 64
  vertices and up to 124 primitives). Slots past the real count are culled, but their invocations run;
- every corner is a vertex of its own: the post-transform cache cannot reuse a vertex between triangles;
- for a pixel program without barycentrics on the card, each invocation also reads the other two corners' rows
  (`LEONIDA_VTX`), three vertices' worth of reads per corner.

At 10,000 groups a frame that is about **3.8 million vertex invocations a frame**, against some 0.6 to 1.2 million
with indexed draws of the real counts. This is the one place found where the emulation does several times the
console's work. Not measured on its own yet.

## Plan

Each step is a switch, off by default, with a launcher in `scripts/rx580`; it becomes the default only after a run
in the same place says it is faster and the picture is the same.

1. **Measure by kind (one run, no code).** `Teste-MedirPlaca.cmd` standing still in a street: the card's time by
   command kind (indirect executions, dispatches, direct mesh draws, plain draws). It says how much of the 75 to
   120 ms is the compute forms and how much the draws. If the draws are under a quarter of it, skip step 3.
2. **Culled corners read nothing (done, `LEONIDA_MESH_EMU_VS_SKIP=1`, `-MeshVsSkip`, `Teste-MeshPulaDescartados.cmd`).**
   The vertex shader branches on the primitive's culled bit before its reads: a culled corner writes a position of
   NaN and zeros and ends. The slots past a group's own count and the primitives it culls then cost a load and a
   branch instead of every row. Translator only (`emit::lower::emu_vs`); passes dxil.dll. If it gains in the same
   place, the vertex shader's reads are a real part of the cost, and step 3 is worth its size.
3. **Indexed draws where the pixel program needs no barycentrics (done, `LEONIDA_MESH_EMU_INDEXED=1`,
   `-MeshIndexed`, `Teste-MeshIndexado.cmd`).** The compute form also writes each primitive's three indices,
   `slot * max_vertices + vertex` (all three the slot's vertex 0 for a culled one, a triangle of no area), after the
   pass's slots: slot `s`'s from `end * group_bytes + s * 12 * max_primitives` (`end` the third control constant).
   A group then takes `12 * max_primitives` more bytes (`mesh_emu::footprint`); the table comes after the indices.
   A pipeline whose mesh program has no per-primitive outputs and whose pixel program needs no vertex shader of its
   own gets `emit::mesh_emu_vs_indexed` (vertex id `/ max_vertices` the slot, `%` the vertex) and draws indexed:
   `DrawIndexedInstanced(3 * max_primitives * groups, 1, ...)` for a direct dispatch, and for an indirect one the
   converter's third command of each pass (`mesh_emu::INDEXED`, 20 bytes, `{3 * max_primitives * groups, 1, 0, 0,
   0}`, a signature of its own). The output buffer is read as `NON_PIXEL_SHADER_RESOURCE | INDEX_BUFFER`
   (`mesh_emu::out_read_state`), and the draw makes `State::cache` forget the title's index buffer, so its next
   indexed draw sets it again. Runs (`LEONIDA_MESH_EMU_RUNS`) are off with it: their slices have no room for
   indices. Tested: the converter's commands on WARP, and the emulated triangle drawn indexed on WARP and on the
   card (`emit::tests::emulated_mesh_triangles_draw_as_mesh_ones`); dxil.dll takes both shaders. Not run in the game
   yet: watch for missing or stretched geometry, and the count of pipelines with `indexed=true` in the log.
   **By turns in one run (`LEONIDA_AB=10,LEONIDA_EXP_MESH_NOT_INDEXED`, `-AbIndexed`, `Teste-MeshIndexadoAB.cmd`,
   2026-12-07).** The separate runs of 2026-12-07 fell in different scenes (3,100 to 5,200 draws a frame), so they
   could not compare. With the switch among the A/B switches, an indexed pipeline is also made with the plain vertex
   shader (`pipeline::host::Emulated::plain`, the same root signature), and each dispatch or execution takes its
   form once (`Emulated::drawn_indexed`): in the switch's phases the plain one is bound over the indexed one
   (`State::emu_draw`) and drawn from the plain commands. The compute form writes its indices in both phases, so the
   plain phases pay those writes too: a gain read from them is if anything a little low.
4. **Merging executions of the same pipeline (only if step 1 says the commands still cost).** Within a run, the
   executions that share a pipeline and differ only in root constants could be one converter dispatch and one
   compute and draw over all their records, the constants read from a table by record. Large, and the runs result
   says the gain is small; last.

## The programs' own counts under emulation (2026-12-07, offline)

`LEONIDA_MESH_COUNTS=1 LEONIDA_WAVE_WHY=1 leonida translate --list` over the 39 mesh programs of the heaviest 60
commands of the RX 580's timing run of 2026-12-07 (a cell): 32 have a place for their own counts, among them
`MS_VS_DepthSkin` f0c7efd2aceb2aaa (47 of the card's 270 ms a frame there) and every `LinearDepth`, `CascadeShadows`
and `PedTransformPreSkin` one; the 7 left at the maxima (M0 made by other than scalar arithmetic) are
`MS_VS_PedTransformD` 0d9099a35c000feb, `MSNC_VS_PedTransformSkinAlpha` a26422c01dcf5612 and five
`MSNC_VS_MirrorReflectionPedTransformSkin*`. The translator does not take the counts in the emulated form
(`lower.rs`: `mesh_counts::on() && !emulate_mesh()`), and they would add little to step 3: an indexed draw shades
only the vertices its indices name (a culled slot's triangle names the slot's vertex 0 and has no area), and the
console's lanes past the count already skip their work by their own branches. What the counts would still save is
the index buffer's length a group (`3 * max_primitives`), which needs a count a group in the draw (compaction):
only after step 3 is measured in the same place.

What will not be done: more work on barriers between executions (the runs settled it).

## A run's converters as one dispatch (2026-12-07, `LEONIDA_MESH_EMU_JOIN`, `-MeshJoin` / `-AbJoin`)

After victory-rx580 (bymsec, GPL-3.0-or-later): its `VICTORY_INDIRECT_WINDOW` clamps a window of the title's mesh
records in one pass instead of one pass a record, and that fork reports 52.8-58.8 ms a frame at 720p and
2,500-3,500 draws on an RX 580 (its `FPS_WAVE_LOG.md`, run 4; another scene and resolution, not comparable as it is).
The runs above left out the barriers but kept a converter dispatch (one group of 64 threads) for each execution.
With the switch (on top of runs), a run's converters are one dispatch of the converter's joined form
(`mesh_emu::joined_converter`), a group an execution, each reading its constants from a job in the list's scratch
memory (`mesh_emu::jobs`) and its records at its offset from the run's lowest record address. Nothing is read ahead
of the title: the run is known when it is recorded, unlike that fork's window. A run with a count in a buffer, or
records more than 1 MiB apart, keeps its converters one by one; the log line "runs per frame whose converters went
as one dispatch" counts both. Tested on WARP against the converters one by one (`indirect::tests::
warp_joined_converter_matches_one_by_one`: the same commands, tables and budget; it fails when the shader ignores an
execution's offset). Not measured in the game yet: `scripts/rx580/Teste-MeshJuntoAB.cmd` (joined and one by one by
turns of 10 s in one run, with the `cableshadow` group by turns too).

## From Vodka Legacy (2026-12-16)

Vodka Legacy (cgz12345, GPL-3.0-or-later) is a community fork of LARP and Vodka for cards without mesh shaders
(Pascal, RDNA 1). Its own README lists Polaris as not stable (an RX 570 hangs), so nothing was taken whole; three of
its ideas were brought over, each behind a switch, off by default:

- **Far shadow cascades without mesh draws (`LEONIDA_SKIP_SHADOW_MESH`, `-ShadowMesh far|keep=N|all`,
  `-AbShadowMesh` / `LEONIDA_EXP_SHADOW_MESH`; `crate::shadow_skip`).** An emulated mesh draw (direct or indirect)
  into a pass of depth alone with a square viewport is taken for a shadow cascade: its number is the depth view's
  first array slice, or the viewport's tile in the depth texture. Cascades from `keep` on (2 for `far`) lose their mesh
  draws; plain draws are never left out. The log counts the cascade draws seen and left out, with the last one's
  texture and viewport, to check the guess at the game's layout. Unit tests for the policy and the cascade number. Not
  measured in the game yet: `scripts/rx580/Teste-SombrasAB.cmd`.
- **Depth-only form (`LEONIDA_MESH_DEPTH_ONLY=1`, `-MeshDepthOnly`).** For an emulated pipeline with no pixel program and
  no render target, the mesh program is translated again with `emit::with_mesh_depth_only`: the compute form writes
  each vertex's position alone (four dwords at row 0, no per-primitive outputs) and the vertex shader reads it alone.
  Taken only where the position is the one output the rasterizer reads (no clip or cull distances, no system value
  but the position), where the slot shrinks, and where the form binds exactly what the plain one binds (it runs under
  the plain one's root signature). Tested: the slot of a program with an attribute (32 x 4 + 32 x 32 bytes to
  32 x 4 + 32 x 16), dxil.dll takes both modules, and the triangle draws on the RX 580 and on WARP, plain, indexed and
  culled (`emit::tests::emulated_mesh_triangles_draw_as_mesh_ones`). `leonida translate` takes `LEONIDA_HOST_MESH=0`
  (mesh programs emulated) and `LEONIDA_MESH_DEPTH_ONLY=1` to check every program offline.
- **Heap indices of two console waves in one host wave are non-uniform (always on; `Shader::mixed_waves`).** Vodka
  Legacy's logical waves of 32 on wave64-only cards are what `LEONIDA_WAVE32_PAIRS` already does; the difference found
  was that it marks every descriptor heap index not a constant `NonUniformResourceIndex` in such programs. Ours marked
  none: the 12 console wave32 programs in groups over 32 threads (both TAA2 resolves, the screen probes' resolve, the
  light probe sort, the sticky lips, the fog's local lights, the water's particles and five water tessellation
  programs) had 0 of their heap handles non-uniform, now all. A value the console keeps in a scalar register, one for
  its wave, can differ between the halves of a host wave; without the mark AMD's driver makes the handle from one
  lane's index and the other half reads another view. This applies under `-Wave32Shared` (the launchers' default)
  and `-Wave32Pairs` alike. A candidate for `-Wave32Pairs`' white blobs at the sunlit prison window (2026-12-04), not
  proven: run `Teste-Wave32Pares.cmd` looking at that window again.
