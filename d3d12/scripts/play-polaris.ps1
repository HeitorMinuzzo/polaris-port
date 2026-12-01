# polaris-port: the settings for a weak PC (6 cores, 16 GB of RAM, an 8 GB card without DLSS such as the RX 580):
# Series S, the title's own dynamic resolution from 540 lines up, and the memory and pass savings other ports
# measured, all at once.
#   scripts\play-polaris.ps1 -Exe <path of your own copy's executable> [other play-nvidia.ps1 switches]
#
# What it sets, and where each came from:
# - LEONIDA_WINDOW_KB=1024, LEONIDA_WINDOW_TAILS=1, LEONIDA_LOOSE_READ=1: copies of the title's memory cut on a
#   1 MiB grid, and their lookups under a read lock (readmet3xt-lab/foxhound's memory saver for 6 and 8 GB cards:
#   about 280 MB less card memory, the same frame rate).
# - LEONIDA_ALLOCATOR_TRIM=1, LEONIDA_KEEP_FREED=0: command allocators taken anew now and then, and freed card memory
#   given back (with the above, srmooon/sixmoon's "save memory", measured there as 21 GB of RAM in use down to
#   16-17 GB at the same frame rate; its windows in the card's memory need resizable BAR, which play-nvidia.ps1
#   already asks for on PCs under 48 GB of RAM).
# - The heat-haze pass (731a39171b568298) left out, as sixmoon does by default: no haze over hot surfaces, less work
#   for the card, and none of its wrong motion inside characters (sixmoon's docs/dlss.md).
#
# -NoWaterLight   the water's light passes (the CS_TransmissionVolumetrics family) left out too: darker, bluer water.
#                 sixmoon measured about 15 ms of the card a frame on a 32-lane card; on a 64-lane card such as the
#                 RX 580 they run without the 32-lane form's costs, so this is not on by default.
# -StreamBound    LEONIDA_STREAM_BOUND=1: vertex streams copied only up to the next texture (less card memory; a
#                 wrong guess shows as broken models: watch characters and vehicles).
# -Lowest         the lowest height of the dynamic resolution (default 540; 480 for the weakest cards).
# -Fsr            AMD FSR 3.1 makes the 1080-line picture in place of the title's upscaler (LEONIDA_UPSCALE=fsr,
#                 leonida-gpu's fsr/upscale.rs, from readmet3xt-lab/foxhound): the title renders a fixed -FsrFrom
#                 lines through its FidelityFX path and AMD's PC upscaler takes that dispatch. Needs AMD's signed
#                 amd_fidelityfx_upscaler_dx12.dll (FidelityFX SDK 2.x, signedbin) in -FidelityFxDir (default
#                 d3d12\amd-sdk\FidelityFX\bin, or LEONIDA_FIDELITYFX_DIR). Without it, the plain path as before.
# -FsrFrom        the render height FSR upscales from (default 720: FSR's quality mode; 540 performance).
# All of it is a starting point, not a measurement on an RX 580: compare with the F3 panel.
param(
    [switch]$NoWaterLight,
    [switch]$StreamBound,
    [ValidateSet('1080', '720', '540', '480')][string]$Lowest = '540',
    [switch]$Fsr,
    [ValidateSet('720', '648', '540', '432', '360')][string]$FsrFrom = '720',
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
