//! polaris-port: indirect mesh executions of a mesh pipeline emulated by a compute and a vertex
//! shader (`crate::pipeline::host::Emulated`), whose group counts only the GPU knows.
//!
//! The converter ([`SOURCE`], one group of 64 threads; in a run, one group an execution with
//! [`join_on`]) reads the title's records (and its count),
//! a thread a record, and lays their groups one after another (a prefix sum over the threads).
//! That run is cut into passes of as many groups as the output buffer holds (`capacity`); a run
//! of more groups than the passes hold is cut there. For each group it writes the group's number
//! in its own record into the output buffer's table ([`layout`]), at the group's place in the run,
//! and for each pass one dispatch of the pass's groups and one draw of `3 * max_primitives`
//! vertices an instance, an instance a group. Each pass is then those two commands, executed
//! with signatures of a dispatch or a draw alone ([`signatures`]), with the output buffer's
//! barriers between them: the compute form takes its slot from its group id and its group in
//! the record from the table (the fourth control constant says where the pass's table begins),
//! the vertex shader its slot from its instance id.
//!
//! Before, each record was a command of its own that set the control constants as well. A
//! command signature that sets root constants made the AMD driver build every execution's
//! commands on the card first: on the RX 580 (Adrenalin, Windows 11) an execution of one record
//! of 4 groups cost 42 us of the card, 35 of them in the two executions with constants, against
//! 3.6 for the same commands sent with signatures of a dispatch or a draw alone; and the one
//! thread that laid out the records cost 100 us an execution with a count of 64
//! (`indirect::tests::card_emulated_mesh_costs`, 2026-12-03). A frame has some 3,000 of them.
//!
//! The commands buffer ([`COMMANDS_BYTES`]): each pass's dispatch from byte 0, [`COMMAND`] bytes
//! apart, then from [`DRAWS`] each pass's draw, then from [`INDEXED`] each pass's indexed draw
//! ([`INDEXED_COMMAND`] bytes apart: `3 * max_primitives` indices a group, for
//! `LEONIDA_MESH_EMU_INDEXED`, [`indexed`]). It rests in the unordered access state.
//!
//! Each record charges the list's budget as the clamp's records do (`crate::indirect`'s
//! `budget`, 2^27 a list): its groups times the threads and vertices a group costs, whole or not
//! at all. A record that does not fit runs empty, as a clamped one does; the records of the 64
//! a thread each are charged in one add, so after one that does not fit none of those 64 do
//! (the next 64 try again). Each thread charging its own record in a loop of compares and swaps
//! on the one word cost 33 us an execution with a count of 64 on the RX 580. The records asked
//! for are noted in the budget buffer's words as the clamp's mesh records are (the log's
//! "indirect mesh dispatches" line). Records past what the passes hold are charged too.
//!
//! The converter begins with a wait for every earlier shader write, as a clamp pass does: the
//! title's culling passes write the records right before. Without it the converter could read
//! a record still being written. On an RX 580 the GPU hung at the first world frame in every run
//! with these executions (device-removed data: in one of one record), and never with them
//! switched off (`LEONIDA_MESH_EMU_INDIRECT=0`); with the wait it has not hung since.

use windows::Win32::Graphics::Direct3D12::*;

/// The most passes.
pub(crate) const MOST_PASSES: u32 = 16;
/// The bytes of a pass's command: a dispatch (3 dwords) or a draw (4 dwords).
pub(crate) const COMMAND: u32 = 16;
/// Where the draws begin in the commands buffer.
pub(crate) const DRAWS: u32 = MOST_PASSES * COMMAND;
/// Where the indexed draws begin in the commands buffer.
pub(crate) const INDEXED: u32 = 2 * DRAWS;
/// The bytes of a pass's indexed draw (5 dwords).
pub(crate) const INDEXED_COMMAND: u32 = 20;
/// The commands buffer's bytes.
pub(crate) const COMMANDS_BYTES: u64 = (INDEXED + MOST_PASSES * INDEXED_COMMAND) as u64;
/// The executions a run records phase by phase at most ([`runs_on`]): each has its commands at
/// its place in the commands buffer, which holds that many.
pub(crate) const RUN_MOST: usize = 32;
/// The bytes of a table entry: a group's number in its record.
const ENTRY: u32 = 4;

pub(crate) const SOURCE: &str = r#"
#ifdef JOINED
// The joined form ([`joined_converter`]): a group an execution of a run, each reading its own
// constants from `jobs` (JOB_BYTES apart), its records at `args_at` bytes past t0 and its commands
// at `cmds_at` bytes into u0. The root constants are set but not read.
#define RS "RootConstants(num32BitConstants=8, b0), SRV(t0), SRV(t1), UAV(u0), UAV(u1), UAV(u2), SRV(t2)"
ByteAddressBuffer jobs : register(t2);
static const uint JOB_BYTES = 48;
#else
#define RS "RootConstants(num32BitConstants=8, b0), SRV(t0), SRV(t1), UAV(u0), UAV(u1), UAV(u2)"
#endif
cbuffer Ask : register(b0) {
    // The records the title asks for at most, their stride, whether it gives a count.
    uint ask_records;
    uint ask_stride;
    uint ask_has_count;
    // The groups a pass holds, the passes, and where the table begins in the output buffer.
    uint ask_capacity;
    uint ask_passes;
    uint ask_table_at;
    // What a group charges the budget: its threads and vertices.
    uint ask_group_cost;
    // 3 x the mesh program's most primitives.
    uint ask_vertices;
};
ByteAddressBuffer args : register(t0);
ByteAddressBuffer count_buf : register(t1);
RWByteAddressBuffer cmds : register(u0);
// The list's work so far, shared with the clamp (`crate::indirect`): past BUDGET, records run
// empty. Words 1 and 2: the largest group count asked for and the groups asked in all; word 3
// the records that ran empty for want of budget.
RWByteAddressBuffer budget : register(u1);
// The output buffer: the table from table_at.
RWByteAddressBuffer table : register(u2);
static const uint DRAWS = 256;
static const uint INDEXED = 512;
static const uint BUDGET = 1u << 27;
static const uint LANES = 64;
groupshared uint sums[LANES];
groupshared uint laid;
// The list's work before the 64 records' add, and the groups of those that fit.
groupshared uint charged;
groupshared uint kept;
groupshared uint largest;
groupshared uint asked;
groupshared uint refused;
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint lane : SV_GroupIndex, uint3 group : SV_GroupID) {
#ifdef JOINED
    uint4 ask0 = jobs.Load4(group.x * JOB_BYTES);
    uint4 ask1 = jobs.Load4(group.x * JOB_BYTES + 16);
    uint2 ask2 = jobs.Load2(group.x * JOB_BYTES + 32);
    uint records = ask0.x, stride = ask0.y, has_count = ask0.z, capacity = ask0.w;
    uint passes = ask1.x, table_at = ask1.y, group_cost = ask1.z, vertices = ask1.w;
    uint args_at = ask2.x, cmds_at = ask2.y;
#else
    uint records = ask_records, stride = ask_stride, has_count = ask_has_count, capacity = ask_capacity;
    uint passes = ask_passes, table_at = ask_table_at, group_cost = ask_group_cost, vertices = ask_vertices;
    uint args_at = 0, cmds_at = 0;
#endif
    if (lane == 0) {
        laid = 0;
        largest = 0;
        asked = 0;
        refused = 0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint n = records;
    if (has_count != 0) {
        n = min(n, count_buf.Load(0));
    }
    uint room = passes * capacity;
    uint was;
    for (uint first = 0; first < n; first += LANES) {
        uint i = first + lane;
        uint x = 0;
        if (i < n) {
            // The console reads X alone; a record over the most a dispatch runs is a slot the
            // title has not filled (as the clamp has it).
            x = args.Load(args_at + i * stride);
            if (x > 65535u) {
                x = 0;
            }
        }
        if (x != 0) {
            InterlockedMax(largest, x, was);
            InterlockedAdd(asked, x, was);
        }
        // The groups of this record and those before it in the 64 (a scan over the threads).
        sums[lane] = x;
        GroupMemoryBarrierWithGroupSync();
        [unroll]
        for (uint d = 1; d < LANES; d <<= 1) {
            uint add = lane >= d ? sums[lane - d] : 0;
            GroupMemoryBarrierWithGroupSync();
            sums[lane] += add;
            GroupMemoryBarrierWithGroupSync();
        }
        uint through = sums[lane];
        // The 64 records' charge in one add (64 x 65,535 groups x a group's cost of at most
        // 3 x 256 + 128 fits in 32 bits). A record fits, whole, if the list's work before the
        // add and the records up to it stay within BUDGET: those that fit are the first ones,
        // so their places in the run are as summed. What the others charged is given back.
        if (lane == LANES - 1) {
            uint before;
            budget.InterlockedAdd(0, through * group_cost, before);
            charged = before;
            kept = 0;
        }
        GroupMemoryBarrierWithGroupSync();
        bool fits = charged < BUDGET && through * group_cost <= BUDGET - charged;
        if (x != 0) {
            if (fits) {
                InterlockedAdd(kept, x, was);
            } else {
                InterlockedAdd(refused, 1, was);
            }
        }
        uint start = laid + through - x;
        uint end = fits ? min(start + x, room) : start;
        for (uint at = start; at < end; at++) {
            table.Store(table_at + at * 4, at - start);
        }
        GroupMemoryBarrierWithGroupSync();
        if (lane == LANES - 1) {
            if (kept != through) {
                budget.InterlockedAdd(0, 0u - (through - kept) * group_cost, was);
            }
            laid += kept;
        }
        GroupMemoryBarrierWithGroupSync();
    }
    if (lane == 0) {
        uint total = min(laid, room);
        for (uint p = 0; p < passes; p++) {
            uint lo = p * capacity;
            uint k = total > lo ? min(total - lo, capacity) : 0;
            cmds.Store3(cmds_at + p * 16, uint3(k, 1, 1));
            cmds.Store4(cmds_at + DRAWS + p * 16, uint4(vertices, k, 0, 0));
            // The same groups drawn indexed: their indices one after another.
            cmds.Store4(cmds_at + INDEXED + p * 20, uint4(vertices * k, 1, 0, 0));
            cmds.Store(cmds_at + INDEXED + p * 20 + 16, 0);
        }
        budget.InterlockedMax(4, largest, was);
        budget.InterlockedAdd(8, asked, was);
        if (refused > 0) {
            budget.InterlockedAdd(12, refused, was);
        }
    }
}
"#;

/// The converter's root signature and pipeline, made on first use.
pub(crate) fn converter() -> Option<(&'static ID3D12RootSignature, &'static ID3D12PipelineState)> {
    static MADE: std::sync::OnceLock<Option<super::Clamp>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let made = crate::host::host()
            .ok_or_else(windows::core::Error::empty)
            .and_then(|h| super::make_from(&h.device, SOURCE));
        match made {
            Ok(c) => Some(c),
            Err(e) => {
                tracing::warn!(error = %e, "no converter for indirect emulated mesh executions: they are dropped");
                None
            }
        }
    })
    .as_ref()
    .map(|c| (&c.root, &c.pso))
}

/// The joined form of the converter ([`SOURCE`] with `JOINED`): one dispatch for a whole run
/// ([`join_on`]), a group an execution, each reading its constants from a job ([`jobs`]) at the
/// root view of parameter 6. Made on first use; `None` (the run's converters then go one by one)
/// if it does not compile.
pub(crate) fn joined_converter() -> Option<(&'static ID3D12RootSignature, &'static ID3D12PipelineState)> {
    static MADE: std::sync::OnceLock<Option<super::Clamp>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let made = crate::host::host()
            .ok_or_else(windows::core::Error::empty)
            .and_then(|h| super::make_from(&h.device, &joined_source()));
        made.map_err(|e| tracing::warn!(error = %e, "no joined converter for runs of emulated mesh executions: one converter each"))
            .ok()
    })
    .as_ref()
    .map(|c| (&c.root, &c.pso))
}

/// [`SOURCE`] in its joined form.
pub(crate) fn joined_source() -> String {
    format!("#define JOINED\n{SOURCE}")
}

/// Whether a run's converters go as one dispatch of the joined form ([`joined_converter`]) instead
/// of one dispatch each (`LEONIDA_MESH_EMU_JOIN=1`; off by default, and only with runs,
/// [`runs_on`]). After the timing runs of victory-rx580 (bymsec, GPL-3.0-or-later), whose
/// `VICTORY_INDIRECT_WINDOW` clamps a window of the title's mesh records in one pass: the title
/// draws its emulated mesh executions one record each, some 2,900 a frame on an RX 580, and each
/// had a converter of its own, a dispatch of one group of 64 threads (on the bench 6.5 of an
/// execution's 15.8 us, with its barriers; the runs left out the barriers and the frame did not
/// move). Here the run is known when it is recorded, so nothing is read ahead of the title.
///
/// The records are read through one root view at the lowest of the run's record addresses, each
/// execution at its offset from it ([`jobs`]): a run whose records lie more than [`JOIN_SPAN`]
/// apart, or that has a count in a buffer, keeps its converters one by one. The groups charge
/// the list's budget in the card's order rather than the title's: which of a run's executions
/// runs empty when the budget runs out (some 2^27 vertices and threads a list) may differ.
/// With `LEONIDA_AB` naming it (diagnostics builds), on and off by turns while the title runs.
pub(crate) fn join_on() -> bool {
    if !runs_on() {
        return false;
    }
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("LEONIDA_MESH_EMU_JOIN") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("LEONIDA_MESH_EMU_JOIN"))
}

/// The bytes of a job of the joined converter (the shader's `JOB_BYTES`): `[records, stride,
/// has_count, capacity, passes, table_at, group_cost, vertices, args_at, cmds_at]`, padded.
pub(crate) const JOB_BYTES: usize = 48;

/// The farthest apart a joined run's record addresses may lie ([`join_on`]): the title keeps a
/// run's records 16 or 32 bytes apart in one buffer.
pub(crate) const JOIN_SPAN: u64 = 1 << 20;

/// One execution of a run as the joined converter takes it: its records' address, stride and
/// most, whether it has a count in a buffer, its slice of the output buffer, 3 x its program's
/// most primitives, and where its commands go in the commands buffer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct JobIn {
    pub(crate) args: u64,
    pub(crate) counted: bool,
    pub(crate) stride: u32,
    pub(crate) max: u32,
    pub(crate) slice: Slice,
    pub(crate) vertices: u32,
    pub(crate) cmds_at: u32,
}

/// The joined converter's jobs for a run, one pass each (as runs have them), and the address its
/// records are read from: `None` if one has a count in a buffer or the records lie more than
/// [`JOIN_SPAN`] apart.
pub(crate) fn jobs(run: &[JobIn]) -> Option<(u64, Vec<[u32; JOB_BYTES / 4]>)> {
    let base = run.iter().map(|j| j.args).min()?;
    let mut out = Vec::with_capacity(run.len());
    for j in run {
        let at = j.args - base;
        if j.counted || at >= JOIN_SPAN {
            return None;
        }
        let mut job = [0; JOB_BYTES / 4];
        job[..10].copy_from_slice(&[
            j.max,
            j.stride,
            0,
            j.slice.capacity,
            1,
            j.slice.table_at,
            j.vertices + 128,
            j.vertices,
            at as u32,
            j.cmds_at,
        ]);
        out.push(job);
    }
    Some((base, out))
}

/// Runs whose converters went as one dispatch ([`join_on`]), and those that could not.
pub(crate) static JOINED: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// The command signatures of a pass: a dispatch alone, a draw alone ([`COMMAND`] bytes apart).
/// Made once for the host, as they name no root signature.
pub(crate) fn signatures() -> Option<&'static (ID3D12CommandSignature, ID3D12CommandSignature)> {
    static MADE: std::sync::OnceLock<Option<(ID3D12CommandSignature, ID3D12CommandSignature)>> =
        std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let made = crate::host::host().ok_or_else(windows::core::Error::empty).and_then(|h| signatures_for(&h.device));
        made.map_err(|e| tracing::warn!(error = %e, "no command signatures for indirect emulated mesh executions: they are dropped"))
            .ok()
    })
    .as_ref()
}

/// [`signatures`] on `device`.
pub(crate) fn signatures_for(device: &ID3D12Device) -> windows::core::Result<(ID3D12CommandSignature, ID3D12CommandSignature)> {
    let make = |kind: D3D12_INDIRECT_ARGUMENT_TYPE| {
        let arg = D3D12_INDIRECT_ARGUMENT_DESC { Type: kind, ..Default::default() };
        let mut made: Option<ID3D12CommandSignature> = None;
        // SAFETY: the description points at a live argument; no root signature is named, as the
        // signature sets no root arguments.
        unsafe {
            device.CreateCommandSignature(
                &D3D12_COMMAND_SIGNATURE_DESC { ByteStride: COMMAND, NumArgumentDescs: 1, pArgumentDescs: &arg, NodeMask: 0 },
                None,
                &mut made,
            )?;
        }
        made.ok_or_else(windows::core::Error::empty)
    };
    Ok((make(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH)?, make(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW)?))
}

/// The command signature of a pass's indexed draw ([`INDEXED_COMMAND`] bytes apart), made once for
/// the host as [`signatures`] are.
pub(crate) fn indexed_signature() -> Option<&'static ID3D12CommandSignature> {
    static MADE: std::sync::OnceLock<Option<ID3D12CommandSignature>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let made = crate::host::host().ok_or_else(windows::core::Error::empty).and_then(|h| indexed_signature_for(&h.device));
        made.map_err(|e| tracing::warn!(error = %e, "no command signature for indexed emulated mesh draws: they draw as before"))
            .ok()
    })
    .as_ref()
}

/// [`indexed_signature`] on `device`.
pub(crate) fn indexed_signature_for(device: &ID3D12Device) -> windows::core::Result<ID3D12CommandSignature> {
    let arg = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED, ..Default::default() };
    let mut made: Option<ID3D12CommandSignature> = None;
    // SAFETY: the description points at a live argument; no root signature is named.
    unsafe {
        device.CreateCommandSignature(
            &D3D12_COMMAND_SIGNATURE_DESC { ByteStride: INDEXED_COMMAND, NumArgumentDescs: 1, pArgumentDescs: &arg, NodeMask: 0 },
            None,
            &mut made,
        )?;
    }
    made.ok_or_else(windows::core::Error::empty)
}

/// polaris-port (`LEONIDA_MESH_EMU_INDEXED=1`, `leonida_shader::emit::mesh_emu_indexed`): the compute forms
/// write each primitive's indices after the slots, and a pipeline whose pixel program needs nothing per
/// primitive or corner draws indexed (`crate::pipeline::host::Emulated::indexed`). A group then takes
/// [`footprint`] bytes; runs are not recorded phase by phase ([`runs_on`]'s slices have no room for indices).
pub(crate) fn indexed() -> bool {
    leonida_shader::emit::mesh_emu_indexed()
}

/// The bytes a group of `group_bytes` (`max_primitives` at most) takes of the output buffer: its
/// slot, and with [`indexed`] its `3 * max_primitives` indices.
pub(crate) fn footprint(group_bytes: u32, max_primitives: u32) -> u32 {
    group_bytes + if indexed() { 12 * max_primitives } else { 0 }
}

/// The output buffer's state while the draws read it: a shader resource, and with [`indexed`] an
/// index buffer as well.
pub(crate) fn out_read_state() -> D3D12_RESOURCE_STATES {
    if indexed() {
        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_INDEX_BUFFER
    } else {
        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
    }
}

/// Since the last frame-rate line: indirect executions of emulated mesh pipelines, and those
/// that went without a wait for every shader write of their own ([`waits_left_out`]).
pub(crate) static EXECUTIONS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// Whether an execution leaves out its wait for every earlier shader write where its host list
/// has had one and nothing recorded since can write (`crate::draw`'s `waited`: no compute
/// pipeline bound, no pipeline that stores, no clamp, no copy, the same host list). On by
/// default; `LEONIDA_MESH_EMU_WAIT_ALWAYS=1` waits before every execution, as before. Each
/// wait is the card finishing all it was given: some 3,000 a frame on an RX 580 in the world,
/// most of them between the executions of one pass of mesh draws, after the title's own wait.
pub(crate) fn waits_left_out() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !crate::switch::on("LEONIDA_MESH_EMU_WAIT_ALWAYS"))
}

/// Whether emulated mesh draws take turns between two sets of their buffers (output and
/// commands, `crate::host::Host::mesh_emu_buffer`): the transitions that put one set back to
/// unordered access ride in the next draw's barrier on the other set, or in the list's end
/// (`crate::host::HostList::emu_next`). Each barrier is the card finishing all it was given;
/// an indirect execution has two instead of three, a direct one one instead of two. On by
/// default; `LEONIDA_MESH_EMU_TURNS=0` keeps one set, each draw putting it back at once.
pub(crate) fn turns() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_MESH_EMU_TURNS").is_none_or(|v| v != "0"))
}

/// Whether indirect executions of emulated mesh programs that follow one another on a list,
/// with only pipeline and root argument sets between, are held and recorded phase by phase
/// (`crate::draw::State::flush_mesh_run`): the converters of the run, one barrier, their compute
/// forms, one barrier, their draws, each execution in its own slice of the output buffer
/// ([`slices`]); in the order of the title's draws. Each barrier is the card finishing all it
/// was given, and these executions are a few groups each: some 3,100 a frame on an RX 580, in
/// runs of about 11. Only with one pass an execution (`LEONIDA_MESH_EMU_PASSES=1`, the
/// launcher's default): with more, a pass's draw must come before the next pass's groups. Off
/// by default (`LEONIDA_MESH_EMU_RUNS=1` turns it on): on an RX 580 it recorded some 226 runs a
/// frame with none falling back, and the card worked as long as without it (median 192 ms a
/// frame against 188, run 2026-12-03 15:26): the waits were not what these executions cost.
pub(crate) fn runs_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_MESH_EMU_RUNS").is_some_and(|v| v == "1") && most_passes() == 1 && !indexed())
}

/// One execution's slice of the output buffer in a run ([`slices`]): its first slot (in its own
/// group's bytes), the slots it holds, and where its table begins, in bytes from the buffer's
/// start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Slice {
    pub(crate) first: u32,
    pub(crate) capacity: u32,
    pub(crate) table_at: u32,
}

impl Slice {
    /// The control constants of the compute form (`[first group, first slot, end of the slots,
    /// table]`): slot `first + g` for group `g`, whose table entry is the `g`th of this slice's
    /// table (the shader reads it at `table + slot * 4`).
    pub(crate) fn compute_ctrl(&self) -> [u32; 4] {
        let table = self.table_at.wrapping_sub(self.first * ENTRY);
        [0, self.first, self.first + self.capacity, table]
    }

    /// The control constants of the vertex shader: instance `i` is slot `first + i`.
    pub(crate) fn draw_ctrl(&self) -> [u32; 4] {
        [0, self.first, self.first + self.capacity, 0]
    }
}

/// The output buffer of `size` bytes cut among a run's executions, each `(group bytes, weight)`:
/// the bytes go by weight (the records an execution may have), each slice starting at a slot of
/// its own group's size and holding its table after its slots, as [`layout`] lays out a whole
/// buffer. `None` if an execution would have no slot.
pub(crate) fn slices(size: u64, wants: &[(u32, u32)]) -> Option<Vec<Slice>> {
    let size = size.min(u64::from(u32::MAX));
    let weights: u64 = wants.iter().map(|&(_, w)| u64::from(w.max(1))).sum();
    let mut start = 0u64;
    let mut out = Vec::with_capacity(wants.len());
    for &(group_bytes, weight) in wants {
        let end = start + size * u64::from(weight.max(1)) / weights.max(1);
        let group_bytes = group_bytes.max(1);
        let first = start.div_ceil(u64::from(group_bytes));
        let begins = first * u64::from(group_bytes);
        let (capacity, table_at) = layout(end.checked_sub(begins)?, group_bytes)?;
        let table_at = u32::try_from(begins + u64::from(table_at)).ok()?;
        out.push(Slice { first: u32::try_from(first).ok()?, capacity, table_at });
        start = end;
    }
    Some(out)
}

/// Runs recorded phase by phase ([`runs_on`]), and held executions that did not run.
pub(crate) static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(crate) static RUN_DROPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// For the frame-rate line: the executions and the waits they left out.
pub(crate) fn line(frames: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    let [all, left] = [0, 1].map(|i| EXECUTIONS[i].swap(0, Relaxed) as f64 / frames);
    if all > 0.0 {
        tracing::info!(
            "indirect executions of emulated mesh pipelines per frame: {all:.0}, {left:.0} of them without a wait for every shader write of their own \
             (LEONIDA_MESH_EMU_WAIT_ALWAYS={})",
            u8::from(!waits_left_out())
        );
    }
    let [runs, drops] = [&RUNS, &RUN_DROPS].map(|c| c.swap(0, Relaxed) as f64 / frames);
    if runs > 0.0 || drops > 0.0 {
        tracing::info!(
            "runs of emulated mesh executions recorded phase by phase per frame: {runs:.1}; held executions that did not run: {drops:.1}              (LEONIDA_MESH_EMU_RUNS)"
        );
    }
    let [joined, apart] = JOINED.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
    if joined > 0.0 || apart > 0.0 {
        tracing::info!(
            "runs per frame whose converters went as one dispatch: {joined:.1}; that kept one each (a count, records far apart): {apart:.1} \
             (LEONIDA_MESH_EMU_JOIN)"
        );
    }
}

/// `LEONIDA_MESH_EMU_PASSES` (4 without it; 1 to [`MOST_PASSES`]).
fn most_passes() -> u32 {
    static MOST: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *MOST.get_or_init(|| {
        std::env::var("LEONIDA_MESH_EMU_PASSES").ok().and_then(|v| v.parse::<u32>().ok()).map_or(4, |n| n.clamp(1, MOST_PASSES))
    })
}

/// Where an indirect execution's groups go in an output buffer of `size` bytes, for groups of
/// `group_bytes`: the groups a pass holds, and where the table begins (after their slots). The
/// table holds an entry for every slot of the most passes; `None` if not one group fits.
pub(crate) fn layout(size: u64, group_bytes: u32) -> Option<(u32, u32)> {
    layout_for(size, group_bytes, most_passes())
}

fn layout_for(size: u64, group_bytes: u32, passes: u32) -> Option<(u32, u32)> {
    let per_group = u64::from(group_bytes.max(1)) + u64::from(ENTRY * passes);
    let capacity = u32::try_from(size / per_group).unwrap_or(u32::MAX).min(65_535);
    let table_at = u32::try_from(u64::from(capacity) * u64::from(group_bytes)).ok()?;
    (capacity > 0).then_some((capacity, table_at))
}

/// The passes of an execution of `records` records: as many as their groups could need (65,535
/// each), at most `LEONIDA_MESH_EMU_PASSES`.
pub(crate) fn passes(records: u32, capacity: u32) -> u32 {
    passes_for(records, capacity, most_passes())
}

fn passes_for(records: u32, capacity: u32, most: u32) -> u32 {
    let needed = (u64::from(records.max(1)) * 65_535).div_ceil(u64::from(capacity.max(1)));
    needed.clamp(1, u64::from(most)) as u32
}

/// The fourth control constant of the compute form in pass `pass`: where that pass's table
/// begins (never 0: the table lies after at least one group's slot).
pub(crate) fn table_of(table_at: u32, capacity: u32, pass: u32) -> u32 {
    table_at + pass * capacity * ENTRY
}

/// An emulated mesh set's output buffer owes its way back from the draw's reading state.
pub(crate) const OWE_OUT: u8 = 1;
/// An emulated mesh set's commands owe their way back from the arguments state.
pub(crate) const OWE_CMDS: u8 = 2;

/// A host list's turns between the two sets of emulated mesh buffers ([`turns`]): the set the
/// next draw takes, and what each set still owes of its way back to unordered access (bits
/// [`OWE_OUT`], [`OWE_CMDS`]). A new recording starts with both sets in unordered access.
#[derive(Default, Debug)]
pub(crate) struct Turn {
    next: usize,
    owed: [u8; 2],
}

impl Turn {
    /// The set the next draw takes (in turn 0 and 1 with `second`, 0 alone without it) and
    /// what it still owes, taken: to be put back before the draw writes it.
    pub(crate) fn next(&mut self, second: bool) -> (usize, u8) {
        let set = if second { self.next } else { 0 };
        self.next = if second { 1 - set } else { 0 };
        (set, self.take(set, OWE_OUT | OWE_CMDS))
    }

    /// `set` owes `bits` from now on.
    pub(crate) fn owe(&mut self, set: usize, bits: u8) {
        self.owed[set] |= bits;
    }

    /// What `set` owes of `bits`, taken (owed no more).
    pub(crate) fn take(&mut self, set: usize, bits: u8) -> u8 {
        let owed = self.owed[set] & bits;
        self.owed[set] &= !bits;
        owed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// polaris-port: a run's executions get slices of the buffer that do not overlap, each with
    /// its table after its slots, the bytes by weight; the compute form's constants find a
    /// group's table entry at the slice's table and its slot inside the slice.
    #[test]
    fn emulated_mesh_runs_cut_the_buffer_into_slices() {
        let size = 1 << 20;
        let wants = [(512, 1), (1000, 2), (96, 1)];
        let s = slices(size, &wants).unwrap();
        let mut end = 0u64;
        for (slice, &(group_bytes, _)) in s.iter().zip(&wants) {
            let begins = u64::from(slice.first) * u64::from(group_bytes);
            assert!(begins >= end, "{slice:?} starts inside the slice before");
            assert_eq!(u64::from(slice.table_at), begins + u64::from(slice.capacity) * u64::from(group_bytes));
            end = u64::from(slice.table_at) + u64::from(slice.capacity) * u64::from(ENTRY * most_passes());
            assert!(end <= size, "{slice:?} goes past the buffer");
            // Group 5's entry: the slice's table, 5 entries on.
            let [_, first, past, table] = slice.compute_ctrl();
            assert_eq!(table.wrapping_add((first + 5) * ENTRY), slice.table_at + 5 * ENTRY);
            assert_ne!(table, 0, "a table of 0 reads as a direct dispatch");
            assert_eq!(past - first, slice.capacity);
            assert_eq!(slice.draw_ctrl(), [0, first, past, 0]);
        }
        // The second wants twice the first's bytes.
        let bytes = |i: usize| u64::from(s[i].capacity) * u64::from(wants[i].0);
        assert!(bytes(1) > bytes(0) * 3 / 2, "{s:?}");
        // No room for a group of more bytes than a slice: none.
        assert_eq!(slices(1000, &[(600, 1), (600, 1)]), None);
    }

    /// polaris-port: with two sets the draws alternate, each set's debt from its last draw is
    /// taken by the other set's next barrier, so a set is never written while it owes; with one
    /// set every draw takes set 0 and gets back what it left owing.
    #[test]
    fn emulated_mesh_sets_take_turns_and_settle_their_debts() {
        let mut t = Turn::default();
        // An indirect execution on set 0: the commands owed from the converter's barrier, the
        // output buffer from the draw's.
        assert_eq!(t.next(true), (0, 0));
        t.owe(0, OWE_CMDS);
        t.owe(0, OWE_OUT);
        // The next draw takes set 1, nothing owed there; its barrier takes set 0's debt.
        assert_eq!(t.next(true), (1, 0));
        assert_eq!(t.take(0, OWE_OUT | OWE_CMDS), OWE_OUT | OWE_CMDS);
        t.owe(1, OWE_OUT);
        // Set 0 again, owing nothing; set 1's debt is still there for this draw's barrier.
        assert_eq!(t.next(true), (0, 0));
        assert_eq!(t.take(1, OWE_OUT | OWE_CMDS), OWE_OUT);
        // A draw that stopped before its barrier leaves its debt for the set's next use.
        t.owe(0, OWE_OUT);
        assert_eq!(t.next(true), (1, 0));
        assert_eq!(t.next(true), (0, OWE_OUT));
        // One set alone: always set 0, its debt handed back at its next use.
        let mut one = Turn::default();
        assert_eq!(one.next(false), (0, 0));
        one.owe(0, OWE_CMDS | OWE_OUT);
        assert_eq!(one.next(false), (0, OWE_CMDS | OWE_OUT));
        assert_eq!(one.take(1, OWE_OUT | OWE_CMDS), 0);
    }

    #[test]
    fn passes_are_as_many_as_needed() {
        // one record of at most 65,535 groups, 16,384 to a pass: 4
        assert_eq!(passes_for(1, 16_384, 4), 4);
        // a pass that holds all: one
        assert_eq!(passes_for(1, 65_535, 4), 1);
        // held to the most asked for
        assert_eq!(passes_for(1_000, 1_000, 1), 1);
    }

    #[test]
    fn the_table_lies_after_the_slots_with_room_for_every_pass() {
        // 64 MiB, groups of 4 KiB, 4 passes: 16,368 groups, the table after them
        let (capacity, table_at) = layout_for(64 << 20, 4096, 4).unwrap();
        assert_eq!(capacity, (64 << 20) / (4096 + 16));
        assert_eq!(table_at, capacity * 4096);
        assert!(u64::from(table_of(table_at, capacity, 3)) + u64::from(capacity) * 4 <= 64 << 20);
        assert!(table_of(table_at, capacity, 0) > 0);
        // held to what a dispatch runs
        assert_eq!(layout_for(1 << 30, 4, 1).unwrap().0, 65_535);
        // not one group
        assert_eq!(layout_for(1000, 4096, 1), None);
    }

    /// polaris-port: a joined run's jobs read each execution's records at its offset from the
    /// lowest address, in the title's order, one pass each; a count in a buffer or records more
    /// than `JOIN_SPAN` apart keep the run's converters one by one.
    #[test]
    fn joined_jobs_read_each_execution_from_the_lowest_record() {
        let slice = |first, capacity, table_at| Slice { first, capacity, table_at };
        let job = |args, slice, cmds_at| JobIn { args, counted: false, stride: 12, max: 1, slice, vertices: 96, cmds_at };
        let run = [job(0x1_0040, slice(0, 10, 640), 0), job(0x1_0020, slice(11, 5, 1100), 1280)];
        let (base, made) = jobs(&run).unwrap();
        assert_eq!(base, 0x1_0020);
        assert_eq!(made[0][..10], [1, 12, 0, 10, 1, 640, 96 + 128, 96, 0x20, 0]);
        assert_eq!(made[1][..10], [1, 12, 0, 5, 1, 1100, 96 + 128, 96, 0, 1280]);
        assert!(made.iter().all(|j| j[10..] == [0, 0]), "the padding");
        let counted = [run[0], JobIn { counted: true, ..run[1] }];
        assert_eq!(jobs(&counted), None, "a count in a buffer");
        let far = [run[0], JobIn { args: 0x1_0040 + JOIN_SPAN, ..run[1] }];
        assert_eq!(jobs(&far), None, "records far apart");
        assert_eq!(jobs(&[]), None);
    }

    /// The joined form keeps the plain form's root parameters 0 to 5 and adds its jobs' view.
    #[test]
    fn the_joined_form_adds_one_root_view() {
        let joined = joined_source();
        assert!(joined.starts_with("#define JOINED\n"));
        assert!(SOURCE.contains("UAV(u2), SRV(t2)\""));
        assert!(SOURCE.contains("static const uint JOB_BYTES = 48;"));
        assert_eq!(JOB_BYTES, 48);
    }
}
