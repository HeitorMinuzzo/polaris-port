//! AMD FSR 3.1 upscaling in place of the title's own FidelityFX upscale, for cards DLSS does not run on (AMD and
//! Intel cards, NVIDIA builds without the `dlss` feature). The title's upscale dispatch is recorded by AMD's PC
//! upscaler at that place of the title's command list, from the same textures into the same output: the title is a
//! FidelityFX caller itself, so its jitter, motion vector scale, render size, exposure and camera planes are handed
//! over as it gives them.
//!
//! Ported from readmet3xt-lab/foxhound (`crates/victory-gpu/src/streamline/fsr_upscale.rs`, GPL-3.0, as this),
//! fitted to this tree's upscale hook ([`crate::list::upscale_now`]) and to the DLL loading of [`super`]:
//!
//! - `LEONIDA_UPSCALE=fsr`: FSR in place of the title's upscale; with `LEONIDA_UPSCALE=dlss`, FSR where DLSS could
//!   not record (no `dlss` feature, not an NVIDIA card). Anything missing (the DLL, its signature, an FSR 3.1 the SDK
//!   offers) leaves the plain stretch, with a warning in the log.
//! - `LEONIDA_FIDELITYFX_DIR`: the folder of AMD's signed `amd_fidelityfx_upscaler_dx12.dll` (FidelityFX SDK 2.x
//!   `signedbin`; default: a `fidelityfx` folder beside our exe, the folder FSR 3 frame generation loads from).
//! - `LEONIDA_FSR_VERSION=4`: FSR 4 where the SDK offers it for the card (RDNA 4 only); else the newest FSR 3.1.
//! - `LEONIDA_FSR_SHARPNESS=<0..1>`: FSR's own sharpening (off unless set above 0).

use std::ffi::{CStr, c_char, c_void};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::{Floats, Header, Library, OK, Resource};

const UPSCALER: &str = "amd_fidelityfx_upscaler_dx12.dll";

// Structure types (ffx_api.h, ffx_upscale.h, ffx_api_dx12.h of FidelityFX SDK 2.x).
const CREATE_BACKEND_DX12: u64 = 0x0000_0002;
const QUERY_GET_VERSIONS: u64 = 4;
const OVERRIDE_VERSION: u64 = 5;
const QUERY_GET_PROVIDER_VERSION: u64 = 6;
const CREATE_UPSCALE: u64 = 0x0001_0000;
const DISPATCH_UPSCALE: u64 = 0x0001_0001;

// Context creation flags (`FfxApiCreateContextUpscaleFlags`, ffx_upscale.h).
const HIGH_DYNAMIC_RANGE: u32 = 1 << 0;
const DEPTH_INVERTED: u32 = 1 << 3;
const AUTO_EXPOSURE: u32 = 1 << 5;
const DYNAMIC_RESOLUTION: u32 = 1 << 6;

/// The field of view the title's camera is taken to have where it gives none (as [`crate::fg`]'s).
const FOV_Y_RADIANS: f32 = 60.0 * std::f32::consts::PI / 180.0;

#[repr(C)]
struct CreateUpscale {
    header: Header,
    flags: u32,
    max_render: [u32; 2],
    max_output: [u32; 2],
    message: *const c_void,
}

#[repr(C)]
struct CreateBackend {
    header: Header,
    device: *mut c_void,
}

#[repr(C)]
struct OverrideVersion {
    header: Header,
    id: u64,
}

#[repr(C)]
struct GetVersions {
    header: Header,
    create_kind: u64,
    device: *mut c_void,
    count: *mut u64,
    ids: *mut u64,
    names: *mut *const c_char,
}

#[repr(C)]
struct ProviderVersion {
    header: Header,
    id: u64,
    name: *const c_char,
}

#[repr(C)]
struct DispatchUpscale {
    header: Header,
    list: *mut c_void,
    /// Colour, depth, motion vectors, exposure, reactive, transparency and composition, output.
    resources: [Resource; 7],
    jitter: Floats,
    motion_scale: Floats,
    render: [u32; 2],
    output: [u32; 2],
    sharpening: bool,
    sharpness: f32,
    frame_ms: f32,
    pre_exposure: f32,
    reset: bool,
    near: f32,
    far: f32,
    fov_y: f32,
    meters: f32,
    flags: u32,
}

const _: () = assert!(size_of::<CreateUpscale>() == 0x30);
const _: () = assert!(size_of::<DispatchUpscale>() == 0x1b0);
const _: () = assert!(std::mem::offset_of!(DispatchUpscale, jitter) == 0x168);
const _: () = assert!(std::mem::offset_of!(DispatchUpscale, near) == 0x19c);

type Context = *mut c_void;
type Create = unsafe extern "C" fn(*mut Context, *mut Header, *const c_void) -> u32;
type Destroy = unsafe extern "C" fn(*mut Context, *const c_void) -> u32;
type Call = unsafe extern "C" fn(*mut Context, *mut Header) -> u32;

struct Ffx {
    _library: Library,
    create: Create,
    destroy: Destroy,
    query: Call,
    dispatch: Call,
    /// The provider asked for, and its name (`3.1.5`).
    provider: (u64, String),
}

/// What a context is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Key {
    output: [u32; 2],
    max_render: [u32; 2],
    flags: u32,
}

/// One context of ours and what it was made for.
struct Made {
    context: Box<Context>,
    key: Key,
}

/// What is kept from upscale to upscale: AMD's DLL (none once it could not be loaded), the context, and contexts let
/// go with the upscales counted when they were.
struct State {
    ffx: Option<Ffx>,
    made: Option<Made>,
    retired: Vec<(Box<Context>, u64)>,
    upscales: u64,
}

// SAFETY: the DLL's functions and its contexts, used under [`STATE`]'s lock.
unsafe impl Send for State {}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Upscales after which a context let go is destroyed: one upscale a frame, and a list recorded in the frame it went
/// may run up to the frames in flight later.
const RETIRED_UPSCALES: u64 = 8;

/// Loads AMD's upscaler (signature checked) and picks the provider for `device`.
fn load(dir: &Path, device: &ID3D12Device) -> Result<Ffx, String> {
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
    };
    let path = std::path::absolute(dir.join(UPSCALER)).map_err(|e| e.to_string())?;
    if !path.is_file() {
        return Err(format!("{} is missing", path.display()));
    }
    super::verify_signature(&path)?;
    let file = super::wide(&path);
    // Its own folder and System32 only, never the current folder.
    // SAFETY: a NUL-terminated full path.
    let module =
        unsafe { LoadLibraryExW(file.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32) };
    if module.is_null() {
        return Err(format!("{UPSCALER} did not load ({})", std::io::Error::last_os_error()));
    }
    let library = Library(module);
    let find = |name: &CStr| {
        // SAFETY: a loaded module and a NUL-terminated name.
        unsafe { GetProcAddress(module, name.as_ptr().cast()) }
            .map(|f| f as *const c_void)
            .ok_or_else(|| format!("{UPSCALER} has no {}", name.to_string_lossy()))
    };
    // SAFETY: the API's exports, with its signatures.
    let (create, destroy, query, dispatch) = unsafe {
        (
            std::mem::transmute::<*const c_void, Create>(find(c"ffxCreateContext")?),
            std::mem::transmute::<*const c_void, Destroy>(find(c"ffxDestroyContext")?),
            std::mem::transmute::<*const c_void, Call>(find(c"ffxQuery")?),
            std::mem::transmute::<*const c_void, Call>(find(c"ffxDispatch")?),
        )
    };
    let provider = choose(offered(query, device.as_raw())?, wants_fsr_4())?;
    Ok(Ffx { _library: library, create, destroy, query, dispatch, provider })
}

/// The upscaler versions the SDK offers for `device`: (id, name).
fn offered(query: Call, device: *mut c_void) -> Result<Vec<(u64, String)>, String> {
    let mut count = 0u64;
    let mut ask = GetVersions {
        header: Header::new(QUERY_GET_VERSIONS),
        create_kind: CREATE_UPSCALE,
        device,
        count: &mut count,
        ids: std::ptr::null_mut(),
        names: std::ptr::null_mut(),
    };
    // SAFETY: a version query naming the host device.
    let code = unsafe { query(std::ptr::null_mut(), &mut ask.header) };
    if code != OK || !(1..=64).contains(&count) {
        return Err(format!("it offers no upscaler for this card (code {code}, {count} offered)"));
    }
    let mut ids = vec![0u64; count as usize];
    let mut names = vec![std::ptr::null::<c_char>(); count as usize];
    ask.ids = ids.as_mut_ptr();
    ask.names = names.as_mut_ptr();
    // SAFETY: as above, with room for `count` of each.
    let code = unsafe { query(std::ptr::null_mut(), &mut ask.header) };
    if code != OK {
        return Err(format!("its upscaler versions could not be asked (code {code})"));
    }
    Ok(ids
        .into_iter()
        .zip(names)
        .take(count as usize)
        .filter(|(_, n)| !n.is_null())
        // SAFETY: NUL-terminated names the DLL keeps.
        .map(|(id, n)| (id, unsafe { CStr::from_ptr(n) }.to_string_lossy().into_owned()))
        .collect())
}

/// `LEONIDA_FSR_VERSION=4`.
fn wants_fsr_4() -> bool {
    std::env::var("LEONIDA_FSR_VERSION").is_ok_and(|v| v.trim() == "4")
}

/// The numbers of a version name (`3.1.5 (beta)` → 3, 1, 5).
fn version_key(name: &str) -> Vec<u32> {
    name.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect()
}

/// The newest FSR 3.1 (the newest FSR 4 first where `fsr_4` and one is offered).
fn choose(offered: Vec<(u64, String)>, fsr_4: bool) -> Result<(u64, String), String> {
    let newest = |major: u32, minor: Option<u32>| {
        offered
            .iter()
            .filter(|(_, n)| {
                let key = version_key(n);
                key.first() == Some(&major) && minor.is_none_or(|m| key.get(1) == Some(&m))
            })
            .max_by(|a, b| version_key(&a.1).cmp(&version_key(&b.1)))
            .cloned()
    };
    if fsr_4 && let Some(best) = newest(4, None) {
        return Ok(best);
    }
    if let Some(best) = newest(3, Some(1)) {
        return Ok(best);
    }
    let names: Vec<&str> = offered.iter().map(|(_, n)| n.as_str()).collect();
    Err(format!("it offers no FSR 3.1 for this card (offered: {})", names.join(", ")))
}

/// `LEONIDA_FSR_SHARPNESS`, if set and above 0.
fn sharpness() -> Option<f32> {
    static S: OnceLock<Option<f32>> = OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("LEONIDA_FSR_SHARPNESS").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|s| *s > 0.0).map(|s| s.min(1.0))
    })
}

/// The context's flags: high dynamic range for a float colour (before the title's tone mapping), inverted depth (the
/// upscale's near beyond its far), automatic exposure where the title gives no exposure texture, and a render size
/// that may change inside the colour texture.
fn create_flags(colour: DXGI_FORMAT, inverted: bool, exposure: bool) -> u32 {
    let mut flags = DYNAMIC_RESOLUTION;
    if matches!(
        colour,
        DXGI_FORMAT_R16G16B16A16_FLOAT | DXGI_FORMAT_R16G16B16A16_TYPELESS | DXGI_FORMAT_R11G11B10_FLOAT | DXGI_FORMAT_R32G32B32A32_FLOAT
    ) {
        flags |= HIGH_DYNAMIC_RANGE;
    }
    if inverted {
        flags |= DEPTH_INVERTED;
    }
    if !exposure {
        flags |= AUTO_EXPOSURE;
    }
    flags
}

/// The context for `key`: the one there is if it fits, else made again (the old one let go, destroyed
/// [`RETIRED_UPSCALES`] upscales later).
fn context_for<'a>(
    ffx: &Ffx,
    made: &'a mut Option<Made>,
    retired: &mut Vec<(Box<Context>, u64)>,
    upscales: u64,
    device: &ID3D12Device,
    key: Key,
) -> Result<&'a mut Made, String> {
    let Key { output, max_render, flags } = key;
    let fits = made.as_ref().is_some_and(|m| {
        m.key.output == output
            && m.key.flags == flags
            && m.key.max_render[0] >= max_render[0]
            && m.key.max_render[1] >= max_render[1]
    });
    if !fits {
        if let Some(old) = made.take() {
            retired.push((old.context, upscales));
        }
        let mut version = OverrideVersion { header: Header::new(OVERRIDE_VERSION), id: ffx.provider.0 };
        let mut backend = CreateBackend { header: Header::new(CREATE_BACKEND_DX12), device: device.as_raw() };
        backend.header.next = &raw mut version.header;
        let mut create = CreateUpscale {
            header: Header::new(CREATE_UPSCALE),
            flags,
            max_render,
            max_output: output,
            message: std::ptr::null(),
        };
        create.header.next = &raw mut backend.header;
        let mut context: Box<Context> = Box::new(std::ptr::null_mut());
        // SAFETY: a creation chain that lives through the call (nothing of it is kept past creation).
        let code = unsafe { (ffx.create)(&mut *context, &mut create.header, std::ptr::null()) };
        if code != OK || context.is_null() {
            return Err(format!("its context was not made (code {code}, output {output:?}, flags {flags:#x})"));
        }
        let mut version = ProviderVersion { header: Header::new(QUERY_GET_PROVIDER_VERSION), id: 0, name: std::ptr::null() };
        // SAFETY: a provider query on the context just made.
        let code = unsafe { (ffx.query)(&mut *context, &mut version.header) };
        let name = if code == OK && !version.name.is_null() {
            // SAFETY: a NUL-terminated name the DLL keeps.
            unsafe { CStr::from_ptr(version.name) }.to_string_lossy().into_owned()
        } else {
            "?".into()
        };
        tracing::info!(
            provider = name,
            output = ?output,
            max_render = ?max_render,
            flags = format_args!("{flags:#x}"),
            "FSR upscaling: context made for the title's upscale"
        );
        *made = Some(Made { context, key });
    }
    Ok(made.as_mut().expect("made above"))
}

/// Destroys the contexts let go at least [`RETIRED_UPSCALES`] upscales ago.
fn reap(ffx: &Ffx, retired: &mut Vec<(Box<Context>, u64)>, upscales: u64) {
    retired.retain_mut(|(context, at)| {
        if upscales < *at + RETIRED_UPSCALES {
            return true;
        }
        // SAFETY: our context, let go upscales ago; nothing in flight names it.
        unsafe { (ffx.destroy)(&mut **context, std::ptr::null()) };
        false
    });
}

/// Records FSR over `inputs` into the open host list `list`, the inputs in the D3D12 states `states` (colour, depth,
/// motion vectors, exposure; the output in unordered access). False if it could not (the caller stretches instead).
/// The list's descriptor heaps and root state are AMD's afterwards: the caller replays the title's.
pub(crate) fn record(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    inputs: &crate::list::UpscaleInputs<'_>,
    states: [u32; 4],
) -> bool {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = guard.get_or_insert_with(|| {
        let dir = super::dir();
        let ffx = match load(&dir, device) {
            Ok(ffx) => {
                tracing::info!(folder = %dir.display(), provider = ffx.provider.1, "FSR upscaling: AMD's PC upscaler loaded (signature valid); the title's upscale is FSR");
                Some(ffx)
            }
            Err(why) => {
                tracing::warn!(folder = %dir.display(), "FSR upscaling: {why}; the upscale stays a stretch");
                None
            }
        };
        State { ffx, made: None, retired: Vec::new(), upscales: 0 }
    });
    let Some(ffx) = s.ffx.as_ref() else { return false };
    s.upscales += 1;
    reap(ffx, &mut s.retired, s.upscales);
    // SAFETY: live resources.
    let (out, colour) = unsafe { (inputs.output.GetDesc(), inputs.colour.GetDesc()) };
    let output = [out.Width as u32, out.Height];
    // The largest render size is the colour texture's, so that a dynamic render size inside it needs no new context.
    let max_render = [colour.Width as u32, colour.Height];
    let render = [
        if inputs.render[0] == 0 { max_render[0] } else { inputs.render[0].min(max_render[0]) },
        if inputs.render[1] == 0 { max_render[1] } else { inputs.render[1].min(max_render[1]) },
    ];
    let flags = create_flags(colour.Format, inputs.near > inputs.far, inputs.exposure.is_some());
    let key = Key { output, max_render, flags };
    let made = match context_for(ffx, &mut s.made, &mut s.retired, s.upscales, device, key) {
        Ok(made) => made,
        Err(why) => {
            static TOLD: std::sync::Once = std::sync::Once::new();
            TOLD.call_once(|| tracing::warn!("FSR upscaling: {why}; the upscale stays a stretch"));
            return false;
        }
    };
    let texture = |r: Option<&ID3D12Resource>, state: u32| r.map_or(Resource::NONE, |r| Resource::texture(r, state));
    let resources = [
        Resource::texture(inputs.colour, states[0]),
        texture(inputs.depth, states[1]),
        texture(inputs.motion, states[2]),
        texture(inputs.exposure, states[3]),
        Resource::NONE,
        Resource::NONE,
        Resource::texture(inputs.output, D3D12_RESOURCE_STATE_UNORDERED_ACCESS.0 as u32),
    ];
    let scale = |s: f32| if s == 0.0 { 1.0 } else { s };
    let sharpness = sharpness();
    let mut dispatch = DispatchUpscale {
        header: Header::new(DISPATCH_UPSCALE),
        list: list.as_raw(),
        resources,
        jitter: Floats { x: inputs.jitter[0], y: inputs.jitter[1] },
        motion_scale: Floats { x: scale(inputs.motion_scale[0]), y: scale(inputs.motion_scale[1]) },
        render,
        output,
        sharpening: sharpness.is_some(),
        sharpness: sharpness.unwrap_or(0.0),
        frame_ms: inputs.frame_ms,
        pre_exposure: if inputs.pre_exposure > 0.0 { inputs.pre_exposure } else { 1.0 },
        reset: inputs.reset,
        near: inputs.near,
        far: inputs.far,
        fov_y: FOV_Y_RADIANS,
        meters: 1.0,
        flags: 0,
    };
    // SAFETY: our context and a filled description of live host textures in the states they are in where `list`
    // records this.
    let code = unsafe { (ffx.dispatch)(&mut *made.context, &mut dispatch.header) };
    if code != OK {
        static TOLD: std::sync::Once = std::sync::Once::new();
        TOLD.call_once(|| tracing::warn!(code, "FSR upscaling: AMD's upscaler refused a dispatch; that upscale is a stretch"));
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered(names: &[&str]) -> Vec<(u64, String)> {
        names.iter().zip(1..).map(|(n, id)| (id, n.to_string())).collect()
    }

    /// The newest FSR 3.1 by default; FSR 4 only when asked for and offered.
    #[test]
    fn the_provider_is_the_newest_3_1_unless_4_is_asked_for() {
        assert_eq!(choose(offered(&["3.1.5", "4.1.2", "2.3.4"]), false), Ok((1, "3.1.5".into())));
        assert_eq!(choose(offered(&["3.1.5", "4.1.2", "2.3.4"]), true), Ok((2, "4.1.2".into())));
        assert_eq!(choose(offered(&["2.3.4", "3.1.4", "3.1.5"]), true), Ok((3, "3.1.5".into())));
        assert_eq!(choose(offered(&["3.1.10", "3.1.9"]), false), Ok((1, "3.1.10".into())));
        assert_eq!(choose(offered(&["3.0.3", "3.1.2 (beta)"]), false), Ok((2, "3.1.2 (beta)".into())));
        assert!(choose(offered(&["2.3.4", "3.0.3"]), false).unwrap_err().contains("2.3.4"));
    }

    #[test]
    fn the_flags_follow_the_inputs() {
        assert_eq!(create_flags(DXGI_FORMAT_R8G8B8A8_UNORM, false, true), DYNAMIC_RESOLUTION);
        assert_eq!(
            create_flags(DXGI_FORMAT_R16G16B16A16_FLOAT, true, false),
            DYNAMIC_RESOLUTION | HIGH_DYNAMIC_RANGE | DEPTH_INVERTED | AUTO_EXPOSURE
        );
    }

    /// The structures are those of the SDK's headers.
    #[test]
    fn the_dispatch_has_the_sdks_layout() {
        assert_eq!(size_of::<Resource>(), 48);
        assert_eq!(std::mem::offset_of!(DispatchUpscale, resources), 0x18);
    }
}
