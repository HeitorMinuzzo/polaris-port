//! polaris-port: the geometry shader that gives a pixel program its barycentrics on a host
//! without them (AMD Polaris: no `SV_Barycentrics`, no `GetAttributeAtVertex`).
//!
//! There a pixel program that reads its barycentrics, or a vertex of an input, reads them from
//! plain inputs instead ([`super::lower::BARY_NAME`], [`super::lower::VERTEX_NAME`]), which an
//! emulated mesh program's own vertex shader writes ([`super::mesh_emu_vs_for`]). A pipeline of
//! the title's own vertex shader has nothing that writes them, and the host refused it (the
//! signatures do not link): on an RX 580 (2026-12-03) the hair strands and the particle effects,
//! some 75 draws a frame. This stage goes between the two and sees the whole triangle: each of
//! its three vertices carries what the pixel program reads of the vertex shader's outputs, the
//! weights of the vertex (1, 0, 0), (0, 1, 0) or (0, 0, 1) in every barycentric input, and,
//! constant, the second and third vertices' values of an element in its vertex inputs. The first
//! vertex is the one the host takes constant inputs from, as the translator takes vertex 0 to be
//! the element itself.
//!
//! Its outputs are the pixel program's inputs, register for register; the position, and the
//! vertex shader's clip and cull distances and target and viewport indices, follow in rows of
//! their own when the pixel program does not read them.

use super::bitcode::{Attr, Term, V};
use super::container::SigElement;
use super::lower::{BARY_NAME, VERTEX_NAME};
use super::shader::{Geometry, Shader};
use crate::ShaderError;
use crate::dxbc::{Container, FourCC};

/// Vertices emitted per triangle.
const VERTICES: u32 = 3;

/// The scalars a geometry shader may emit per invocation (vertices times output components).
const MAX_SCALARS: u32 = 1024;

/// Where an output's columns come from.
#[derive(Clone, Copy)]
enum Source {
    /// Input `id` from column `col` on, at the vertex emitted.
    Vertex { id: usize, col: u8 },
    /// Input `id` from column `col` on, at vertex `k` of the triangle, for every vertex.
    Corner { id: usize, col: u8, k: u32 },
    /// The vertex's barycentric weights.
    Weights,
    /// The triangle's number.
    Primitive,
}

/// The geometry shader (a DXIL container) between the translated vertex shader `vs` and the
/// translated pixel shader `ps` (both as [`super::HostShader::dxil`]) of a pipeline whose pixel
/// shader reads the inputs only a stage of ours writes ([`super::needs_own_mesh_vs`]).
pub fn barycentric_gs(vs: &[u8], ps: &[u8]) -> Result<Vec<u8>, ShaderError> {
    let sig = |dxil: &[u8], fourcc| -> Result<Vec<SigElement>, ShaderError> {
        let c = Container::parse(dxil)?;
        match c.part(fourcc) {
            Some(part) => super::signature(part.data),
            None => Ok(Vec::new()),
        }
    };
    build(sig(vs, FourCC::OSG1)?, &sig(ps, FourCC::ISG1)?)
}

fn unsupported(what: &'static str) -> ShaderError {
    ShaderError::Unsupported { offset: 0, what }
}

/// Whether `e` is one of the inputs only a stage of ours writes.
fn ours(e: &SigElement) -> bool {
    e.kind == 0 && (e.name == BARY_NAME || e.name == VERTEX_NAME)
}

/// The vertex shader output that holds the pixel input `e`'s columns: the same semantic in the
/// same register.
fn written(outputs: &[SigElement], e: &SigElement) -> Option<usize> {
    outputs.iter().position(|m| {
        m.kind == e.kind
            && m.index == e.index
            && (e.kind != 0 || m.name == e.name)
            && m.row == e.row
            && m.col <= e.col
            && e.col + e.cols <= m.col + m.cols
    })
}

/// [`barycentric_gs`] from the vertex shader's outputs and the pixel shader's inputs.
fn build(mut inputs: Vec<SigElement>, ps: &[SigElement]) -> Result<Vec<u8>, ShaderError> {
    if inputs.iter().any(|e| e.row.is_none()) {
        return Err(unsupported("a vertex output without a register before the barycentric stage"));
    }
    for e in &mut inputs {
        // As `rect_list_gs` declares them: the modes a vertex shader's outputs carry.
        e.interp = match (e.kind, e.comp) {
            (3, _) => 4,
            (0 | 6 | 7, 9) => 2,
            (0, _) => 1,
            _ => 0,
        };
        e.usage = (1 << e.cols) - 1;
    }
    let mut plan: Vec<(SigElement, Source)> = Vec::new();
    for e in ps {
        if e.row.is_none() {
            continue;
        }
        let mut out = SigElement { usage: (1 << e.cols) - 1, ..e.clone() };
        let source = match e.kind {
            0 if e.name == BARY_NAME => {
                if e.comp != 9 || e.cols != 3 {
                    return Err(unsupported("barycentric weights not of three floats"));
                }
                Source::Weights
            }
            0 if e.name == VERTEX_NAME => {
                // Vertex k of the pixel program's own element at the row and column the index
                // names (`plain_vertex_input`).
                let (place, k) = (e.index / 2, e.index % 2 + 1);
                let column = (place % 4) as u8;
                let own = ps
                    .iter()
                    .find(|i| i.row == Some(place / 4) && (i.col..i.col + i.cols).contains(&column) && !ours(i))
                    .ok_or(unsupported("a vertex input of no element of the pixel shader"))?;
                let id = written(&inputs, own).ok_or(unsupported("a vertex input the vertex shader does not write"))?;
                if inputs[id].comp != e.comp {
                    return Err(unsupported("a vertex input of another type than its element"));
                }
                out.interp = 1;
                Source::Corner { id, col: column - inputs[id].col, k }
            }
            10 => match written(&inputs, e) {
                Some(id) => Source::Vertex { id, col: e.col - inputs[id].col },
                None => {
                    out.interp = 1;
                    Source::Primitive
                }
            },
            // What the rasterizer makes, not the stages before it.
            12 | 13 | 14 | 15 | 28 | 29 => continue,
            _ => {
                let id = written(&inputs, e).ok_or(unsupported("a pixel input the vertex shader does not write"))?;
                if inputs[id].comp != e.comp {
                    return Err(unsupported("a pixel input of another type than the vertex output"));
                }
                Source::Vertex { id, col: e.col - inputs[id].col }
            }
        };
        plan.push((out, source));
    }
    // The position, and what the rasterizer takes from the vertex shader, in rows of their own
    // when the pixel shader does not read them.
    for (id, e) in inputs.iter().enumerate() {
        let needed = matches!(e.kind, 3..=7);
        if !needed || plan.iter().any(|(o, _)| o.kind == e.kind && o.index == e.index) {
            continue;
        }
        let row = plan.iter().filter_map(|(o, _)| o.row).map(|r| r + 1).max().unwrap_or(0);
        plan.push((SigElement { row: Some(row), col: 0, ..e.clone() }, Source::Vertex { id, col: 0 }));
    }
    if !plan.iter().any(|(o, _)| o.kind == 3) {
        return Err(unsupported("a vertex shader without a position before the barycentric stage"));
    }
    let scalars: u32 = plan.iter().map(|(e, _)| u32::from(e.cols)).sum();
    if scalars * VERTICES > MAX_SCALARS {
        return Err(unsupported("more output components than a geometry shader emits"));
    }

    let mut s = Shader::new(false);
    s.geometry = Some(Geometry { max_vertices: VERTICES });
    s.inputs = inputs;
    s.outputs = plan.iter().map(|(e, _)| e.clone()).collect();
    let b = s.entry;
    let primitive = plan
        .iter()
        .any(|(_, src)| matches!(src, Source::Primitive))
        .then(|| s.op(b, "primitiveID.i32", Attr::ReadNone, s.t.i32, 108, &[]));
    let stream = s.m.i8(0);
    for vertex in 0..VERTICES {
        for (id, (e, source)) in plan.iter().enumerate() {
            let float = e.comp == 9;
            for c in 0..e.cols {
                let value = match *source {
                    Source::Vertex { id, col } => load(&mut s, id, col + c, vertex),
                    Source::Corner { id, col, k } => load(&mut s, id, col + c, k),
                    Source::Weights => s.m.f32(if u32::from(c) == vertex { 1f32.to_bits() } else { 0 }),
                    Source::Primitive => primitive.expect("made above"),
                };
                let name = if float { "storeOutput.f32" } else { "storeOutput.i32" };
                let args = [s.m.i32(id as u32), s.m.i32(0), s.m.i8(c), value];
                s.op(b, name, Attr::NoUnwind, s.t.void, 5, &args);
            }
        }
        s.op(b, "emitStream", Attr::NoUnwind, s.t.void, 97, &[stream]);
    }
    s.m.terminate(b, Term::Ret);
    Ok(s.finish())
}

/// Column `col` of input `id` at vertex `vertex` of the triangle.
fn load(s: &mut Shader, id: usize, col: u8, vertex: u32) -> V {
    let (name, ty) = if s.inputs[id].comp == 9 {
        ("loadInput.f32", s.t.f32)
    } else {
        ("loadInput.i32", s.t.i32)
    };
    let args = [s.m.i32(id as u32), s.m.i32(0), s.m.i8(col), s.m.i32(vertex)];
    let entry = s.entry;
    s.op(entry, name, Attr::ReadNone, ty, 4, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(name: &str, index: u32, kind: u8, comp: u8, interp: u8, row: u32, cols: u8) -> SigElement {
        SigElement {
            name: name.into(),
            index,
            kind,
            comp,
            interp,
            row: Some(row),
            col: 0,
            cols,
            usage: (1 << cols) - 1,
            half: false,
        }
    }

    /// A vertex shader's position and two float4s.
    fn vs_outputs() -> Vec<SigElement> {
        vec![
            element("SV_Position", 0, 3, 9, 0, 0, 4),
            element("TEXCOORD", 0, 0, 9, 0, 1, 4),
            element("TEXCOORD", 1, 0, 9, 0, 2, 4),
        ]
    }

    /// A pixel shader that reads its barycentrics and the second and third vertices of
    /// TEXCOORD1's first column, as the translator declares them on a host without
    /// barycentrics (TEXCOORD1 constant, the vertices beside it).
    fn ps_inputs() -> Vec<SigElement> {
        vec![
            element("SV_Position", 0, 3, 9, 4, 0, 4),
            element("TEXCOORD", 0, 0, 9, 2, 1, 4),
            element("TEXCOORD", 1, 0, 9, 1, 2, 1),
            element(BARY_NAME, 0, 0, 9, 2, 3, 3),
            element(VERTEX_NAME, 2 * (4 * 2), 0, 9, 1, 4, 1),
            element(VERTEX_NAME, 2 * (4 * 2) + 1, 0, 9, 1, 5, 1),
        ]
    }

    /// The stage is a geometry shader of three vertices whose outputs are the pixel shader's
    /// inputs, register for register; the validator, where there is one, accepts it.
    #[test]
    fn the_barycentric_stage_links_with_the_pixel_shader() {
        let gs = build(vs_outputs(), &ps_inputs()).unwrap();
        let c = Container::parse(&gs).unwrap();
        assert_eq!(c.part(FourCC::DXIL).unwrap().data[..4], [0x66, 0, 2, 0]);
        let outs = super::super::signature(c.part(FourCC::OSG1).unwrap().data).unwrap();
        let ps = ps_inputs();
        assert_eq!(outs.len(), ps.len());
        for (o, i) in outs.iter().zip(&ps) {
            assert_eq!((&o.name, o.index, o.row, o.col, o.cols, o.comp), (&i.name, i.index, i.row, i.col, i.cols, i.comp));
        }
        #[cfg(windows)]
        if let Ok(mut v) = super::super::validator::Validator::load(super::super::validator::Validator::default_path().as_deref()) {
            v.validate(&mut gs.clone()).unwrap();
        }
    }

    /// The position goes in a row of its own when the pixel shader does not read it; an input
    /// the vertex shader does not write is refused.
    #[test]
    fn positions_are_kept_and_unwritten_inputs_refused() {
        let gs = build(vs_outputs(), &ps_inputs()[1..]).unwrap();
        let c = Container::parse(&gs).unwrap();
        let outs = super::super::signature(c.part(FourCC::OSG1).unwrap().data).unwrap();
        let position = outs.iter().find(|o| o.kind == 3).unwrap();
        assert_eq!(position.row, Some(6));
        let mut missing = ps_inputs();
        missing.push(element("TEXCOORD", 7, 0, 9, 2, 7, 4));
        assert!(build(vs_outputs(), &missing).is_err());
    }

    /// Run by hand (`BARY_PS_DIR=<dir> cargo test -p leonida-shader -- --ignored
    /// barycentric_stages_of_translated_pixel_programs`): for each translated pixel program
    /// (`.dxil`) there that reads the inputs only a stage of ours writes, the stage made for a
    /// vertex shader that writes the program's own inputs in the same registers, through the
    /// validator. The programs are the user's own: nothing of them is kept here.
    #[test]
    #[ignore]
    fn barycentric_stages_of_translated_pixel_programs() {
        let Some(dir) = std::env::var_os("BARY_PS_DIR") else { return };
        #[cfg(windows)]
        let mut v = super::super::validator::Validator::load(super::super::validator::Validator::default_path().as_deref()).unwrap();
        let (mut made, mut bad) = (0, Vec::new());
        for f in std::fs::read_dir(dir).unwrap().flatten() {
            let ps = std::fs::read(f.path()).unwrap();
            if !super::super::needs_own_mesh_vs(&ps) {
                continue;
            }
            let c = Container::parse(&ps).unwrap();
            let inputs = super::super::signature(c.part(FourCC::ISG1).unwrap().data).unwrap();
            let mut vs: Vec<SigElement> = inputs.iter().filter(|e| e.row.is_some() && !ours(e) && ![12, 13, 14, 15, 28, 29].contains(&e.kind)).cloned().collect();
            if !vs.iter().any(|e| e.kind == 3) {
                let next = inputs.iter().filter_map(|e| e.row).max().unwrap_or(0) + 1;
                vs.push(element("SV_Position", 0, 3, 9, 0, next.min(31), 4));
            }
            match build(vs, &inputs) {
                Ok(mut gs) => {
                    made += 1;
                    #[cfg(windows)]
                    if let Err(e) = v.validate(&mut gs) {
                        bad.push(format!("{}: {}", f.path().display(), e.lines().next().unwrap_or("")));
                    }
                    let _ = &mut gs;
                }
                Err(e) => bad.push(format!("{}: {e}", f.path().display())),
            }
        }
        println!("{made} stages made");
        assert!(bad.is_empty(), "{}", bad.join("
"));
    }

    /// A vertex input of one column names a column inside its element (not the first), and is
    /// packed into the free column of the element's own row: the stage takes that column of the
    /// vertex shader's output, and the validator accepts the packed row.
    #[test]
    fn one_column_vertex_inputs_beside_their_element_link() {
        let mut texcoord = element("TEXCOORD", 1, 0, 9, 1, 2, 3);
        texcoord.usage = 0b100;
        let vertex = |k: u32, row: u32, col: u8| {
            let mut e = element(VERTEX_NAME, 2 * (4 * 2 + 2) + k, 0, 9, 1, row, 1);
            e.col = col;
            e
        };
        let ps = vec![
            element("SV_Position", 0, 3, 9, 4, 0, 4),
            element("TEXCOORD", 0, 0, 9, 2, 1, 4),
            texcoord,
            vertex(0, 2, 3),
            vertex(1, 4, 0),
            element(BARY_NAME, 0, 0, 9, 2, 3, 3),
        ];
        let gs = build(vs_outputs(), &ps).unwrap();
        let c = Container::parse(&gs).unwrap();
        let outs = super::super::signature(c.part(FourCC::OSG1).unwrap().data).unwrap();
        let packed = outs.iter().find(|o| o.name == VERTEX_NAME && o.index == 2 * (4 * 2 + 2)).unwrap();
        assert_eq!((packed.row, packed.col, packed.cols), (Some(2), 3, 1));
        #[cfg(windows)]
        if let Ok(mut v) = super::super::validator::Validator::load(super::super::validator::Validator::default_path().as_deref()) {
            v.validate(&mut gs.clone()).unwrap();
        }
    }
}
