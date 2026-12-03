//! polaris-port: indirect mesh executions of a mesh pipeline emulated by a compute and a vertex
//! shader (`crate::pipeline::host::Emulated`), whose group counts only the GPU knows.
//!
//! The converter ([`SOURCE`], one group of 64 threads) reads the title's records (and its count),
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
//! apart, then from [`DRAWS`] each pass's draw. It rests in the unordered access state.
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
/// The commands buffer's bytes.
pub(crate) const COMMANDS_BYTES: u64 = 2 * DRAWS as u64;
/// The bytes of a table entry: a group's number in its record.
const ENTRY: u32 = 4;

pub(crate) const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=8, b0), SRV(t0), SRV(t1), UAV(u0), UAV(u1), UAV(u2)"
cbuffer Ask : register(b0) {
    // The records the title asks for at most, their stride, whether it gives a count.
    uint records;
    uint stride;
    uint has_count;
    // The groups a pass holds, the passes, and where the table begins in the output buffer.
    uint capacity;
    uint passes;
    uint table_at;
    // What a group charges the budget: its threads and vertices.
    uint group_cost;
    // 3 x the mesh program's most primitives.
    uint vertices;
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
void main(uint lane : SV_GroupIndex) {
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
            x = args.Load(i * stride);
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
            cmds.Store3(p * 16, uint3(k, 1, 1));
            cmds.Store4(DRAWS + p * 16, uint4(vertices, k, 0, 0));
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
}
