//! polaris-port: indirect mesh executions of a mesh pipeline emulated by a compute and a vertex
//! shader (`crate::pipeline::host::Emulated`), whose group counts only the GPU knows.
//!
//! One thread of [`SOURCE`] reads the title's records (and its count), lays their groups one
//! after another and cuts that run into passes of as many groups as the output buffer holds
//! (`capacity`). For each pass it writes, per record that has groups in it, a command for the
//! compute form (its control constants: the record's first group in the pass, the first slot,
//! the capacity; then a dispatch of the groups) and one for the vertex shader (the constants,
//! then a draw of `3 * max_primitives` vertices an instance, an instance a group), and the
//! pass's command count. Each pass is then two executions of those commands with the output
//! buffer's barriers between them. A run of more groups than the passes hold is cut there.
//!
//! The commands buffer: the passes' counts from byte 0 ([`HEADER`] bytes), then each pass's room
//! for `records` compute commands ([`COMPUTE`] bytes each), then the same for draw commands
//! ([`DRAW`] bytes each). It rests in the unordered access state.
//!
//! Each record charges the list's budget as the clamp's records do (`crate::indirect`'s
//! `budget`, 2^27 a list): its groups times the threads and vertices a group costs. A record that
//! does not fit runs empty, as a clamped one does. The records asked for are noted in the budget
//! buffer's words as the clamp's mesh records are (the log's "indirect mesh dispatches" line).
//!
//! The converter begins with a wait for every earlier shader write, as a clamp pass does: the
//! title's culling passes write the records right before. Without it the converter could read
//! a record still being written. On an RX 580 the GPU hung at the first world frame in every run
//! with these executions (device-removed data: in one of one record), and never with them
//! switched off (`LEONIDA_MESH_EMU_INDIRECT=0`); the budget alone did not stop it, and whether
//! this wait does is still to be seen in the game.

use windows::Win32::Graphics::Direct3D12::*;

/// The commands buffer's bytes before the compute commands: a count a pass.
pub(crate) const HEADER: u32 = 64;
/// The most passes (one count each in [`HEADER`]).
pub(crate) const MOST_PASSES: u32 = HEADER / 4;
/// A compute command: 4 constants and a dispatch.
pub(crate) const COMPUTE: u32 = 28;
/// A draw command: 4 constants and a draw.
pub(crate) const DRAW: u32 = 32;

pub(crate) const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=8, b0), SRV(t0), SRV(t1), UAV(u0), UAV(u1)"
cbuffer Ask : register(b0) {
    // The records the title asks for at most: each pass's room for commands.
    uint records;
    uint stride;
    uint has_count;
    // The groups the output buffer holds.
    uint capacity;
    // 3 x the mesh program's most primitives.
    uint vertices;
    uint passes;
    // Where the draw commands begin.
    uint draw_at;
    // What a group charges the budget: its threads and vertices.
    uint group_cost;
};
ByteAddressBuffer args : register(t0);
ByteAddressBuffer count_buf : register(t1);
RWByteAddressBuffer cmds : register(u0);
// The list's work so far, shared with the clamp (`crate::indirect`): past BUDGET, records run
// empty. Words 1 and 2: the largest group count asked for and the groups asked in all; word 3
// the records that ran empty for want of budget.
RWByteAddressBuffer budget : register(u1);
static const uint HEADER = 64;
static const uint BUDGET = 1u << 27;
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void main() {
    for (uint p = 0; p < passes; p++) {
        cmds.Store(p * 4, 0);
    }
    uint n = records;
    if (has_count != 0) {
        n = min(n, count_buf.Load(0));
    }
    uint room = passes * capacity;
    uint start = 0;
    uint largest = 0;
    uint asked = 0;
    uint refused = 0;
    for (uint i = 0; i < n && start < room; i++) {
        // The console reads X alone; a record over the most a dispatch runs is a slot the
        // title has not filled (as the clamp has it).
        uint x = args.Load(i * stride);
        if (x == 0 || x > 65535u) {
            continue;
        }
        largest = max(largest, x);
        asked += x;
        // The record's charge, whole or not at all (x * group_cost fits: 65,535 x < 2^16).
        uint c = x * group_cost;
        uint before;
        budget.InterlockedOr(0, 0, before);
        bool fits = false;
        [allow_uav_condition]
        while (before < BUDGET && BUDGET - before >= c) {
            uint prev;
            budget.InterlockedCompareExchange(0, before, before + c, prev);
            if (prev == before) {
                fits = true;
                break;
            }
            before = prev;
        }
        if (!fits) {
            refused += 1;
            continue;
        }
        uint end = min(start + x, room);
        for (uint q = start / capacity; q * capacity < end; q++) {
            uint lo = max(start, q * capacity);
            uint hi = min(end, (q + 1) * capacity);
            uint k = cmds.Load(q * 4);
            uint slot = lo - q * capacity;
            uint c = HEADER + (q * records + k) * 28;
            cmds.Store4(c, uint4(lo - start, slot, capacity, 0));
            cmds.Store3(c + 16, uint3(hi - lo, 1, 1));
            uint d = draw_at + (q * records + k) * 32;
            cmds.Store4(d, uint4(0, slot, capacity, 0));
            cmds.Store4(d + 16, uint4(vertices, hi - lo, 0, 0));
            cmds.Store(q * 4, k + 1);
        }
        start = end;
    }
    uint was;
    budget.InterlockedMax(4, largest, was);
    budget.InterlockedAdd(8, asked, was);
    if (refused > 0) {
        budget.InterlockedAdd(12, refused, was);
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

/// The command signatures of an emulated mesh pipeline's passes: the compute form's (its control
/// constants at root parameter `cs_ctrl`, then a dispatch) and the vertex shader's (`vs_ctrl`,
/// then a draw).
pub(crate) fn signatures(
    device: &ID3D12Device,
    (cs_root, cs_ctrl): (&ID3D12RootSignature, u32),
    (root, vs_ctrl): (&ID3D12RootSignature, u32),
) -> windows::core::Result<(ID3D12CommandSignature, ID3D12CommandSignature)> {
    let constants = |param| D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT,
        Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
            Constant: D3D12_INDIRECT_ARGUMENT_DESC_0_1 {
                RootParameterIndex: param,
                DestOffsetIn32BitValues: 0,
                Num32BitValuesToSet: leonida_shader::emit::MESH_EMU_CONSTANTS,
            },
        },
    };
    let make = |args: &[D3D12_INDIRECT_ARGUMENT_DESC], stride, root: &ID3D12RootSignature| {
        let mut made: Option<ID3D12CommandSignature> = None;
        // SAFETY: the description points at live arguments; the root signature is live.
        unsafe {
            device.CreateCommandSignature(
                &D3D12_COMMAND_SIGNATURE_DESC {
                    ByteStride: stride,
                    NumArgumentDescs: args.len() as u32,
                    pArgumentDescs: args.as_ptr(),
                    NodeMask: 0,
                },
                root,
                &mut made,
            )?;
        }
        made.ok_or_else(windows::core::Error::empty)
    };
    let dispatch = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() };
    let draw = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DRAW, ..Default::default() };
    Ok((make(&[constants(cs_ctrl), dispatch], COMPUTE, cs_root)?, make(&[constants(vs_ctrl), draw], DRAW, root)?))
}

/// The passes, and where the draw commands begin, for `records` records in a commands buffer of
/// `size` bytes: as many passes as the records' groups could need (65,535 each), at most
/// `LEONIDA_MESH_EMU_PASSES` (4 without it; 1 to 16) and as many as the buffer has room for.
/// `None` if not even one pass fits.
pub(crate) fn passes(records: u32, capacity: u32, size: u64) -> Option<(u32, u32)> {
    static MOST: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    let most = *MOST.get_or_init(|| {
        std::env::var("LEONIDA_MESH_EMU_PASSES")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .map_or(4, |n| n.clamp(1, MOST_PASSES))
    });
    let records = u64::from(records.max(1));
    let needed = (records * 65_535).div_ceil(u64::from(capacity.max(1)));
    let fit = size.saturating_sub(u64::from(HEADER)) / (records * u64::from(COMPUTE + DRAW));
    let passes = needed.min(u64::from(most)).min(fit);
    if passes == 0 {
        return None;
    }
    let draw_at = u64::from(HEADER) + passes * records * u64::from(COMPUTE);
    Some((passes as u32, u32::try_from(draw_at).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_are_as_many_as_needed_and_fit() {
        // one record of at most 65,535 groups, 16,384 to a pass: 4
        assert_eq!(passes(1, 16_384, 1 << 20), Some((4, 64 + 4 * 28)));
        // a buffer that holds all: one
        assert_eq!(passes(1, 65_535, 1 << 20), Some((1, 64 + 28)));
        // room for two passes of 1,000 records
        assert_eq!(passes(1_000, 1_000, 64 + 2 * 1_000 * 60 + 10).map(|p| p.0), Some(2));
        // no room for one
        assert_eq!(passes(1_000, 1_000, 1_000), None);
    }
}
