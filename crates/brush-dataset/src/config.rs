use brush_render::AlphaMode;
use clap::Args;
use serde::{Deserialize, Serialize};

/// Default cache budget for packed scene batches. Native: min(6 GiB, 1/4 of
/// system RAM), floored at 512 MiB — on a 16 GiB unified-memory Mac that's
/// 4 GiB, leaving the rest for the GPU working set that shares the same RAM.
/// Wasm: 2 GiB, since the whole heap is bounded by browser limits.
#[cfg(not(target_family = "wasm"))]
fn default_max_scene_batch_cache_size() -> u64 {
    const GIB: u64 = 1024 * 1024 * 1024;
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    (sys.total_memory() / 4).clamp(GIB / 2, 6 * GIB)
}
#[cfg(target_family = "wasm")]
fn default_max_scene_batch_cache_size() -> u64 {
    2 * 1024 * 1024 * 1024
}

#[derive(Clone, Debug, Args, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ModelConfig {
    /// SH degree of splats.
    #[arg(
        long,
        help_heading = "Model Options",
        default_value = "3",
        value_parser = clap::value_parser!(u32).range(0..=4)
    )]
    pub sh_degree: u32,
}

#[derive(Clone, Debug, Args, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LoadDatasetConfig {
    /// Max nr. of frames of dataset to load
    #[arg(long, help_heading = "Dataset Options")]
    pub max_frames: Option<usize>,
    /// Max resolution of images to load.
    #[arg(long, help_heading = "Dataset Options", default_value = "1920")]
    pub max_resolution: u32,
    /// Create an eval dataset by selecting every nth image
    #[arg(long, help_heading = "Dataset Options")]
    pub eval_split_every: Option<usize>,
    /// Load only every nth frame
    #[arg(long, help_heading = "Dataset Options")]
    pub subsample_frames: Option<u32>,
    /// Load only every nth point from the initial sfm data
    #[arg(long, help_heading = "Dataset Options")]
    pub subsample_points: Option<u32>,
    /// Whether to interpret an alpha channel (or masks) as transparency or masking.
    #[arg(long, help_heading = "Dataset Options")]
    pub alpha_mode: Option<AlphaMode>,
    /// Invert mask images, so white means "ignore this pixel" instead of "keep it".
    #[arg(long, help_heading = "Dataset Options", default_value = "false")]
    pub invert_masks: bool,
    /// Dataset units per metre. Camera positions and initial splats are divided
    /// by this on load so training runs in metres, and exports multiply back.
    /// E.g. 1000 for a scene reconstructed in millimetres.
    #[arg(long, help_heading = "Dataset Options", default_value = "1.0")]
    pub units_per_meter: f32,
    /// Max size of the cache for frames of the dataset, larger values usually improve performance for large datasets at the cost of more memory usage, can be e.g. 6G, 6000M, 6000MiB, 6000MB, or plain bytes. Defaults to min(6 GiB, 1/4 of system RAM).
    // `max-cache-bytes` is this fork's original name for the flag; gsplata passes it.
    #[arg(long, visible_alias = "max-cache-bytes", help_heading = "Dataset Options", default_value_t = default_max_scene_batch_cache_size(), value_parser = parse_size)]
    pub max_scene_batch_cache_size: u64,
}

fn parse_size(s: &str) -> Result<u64, parse_size::Error> {
    parse_size::parse_size(s)
}
