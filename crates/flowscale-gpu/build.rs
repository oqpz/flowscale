use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHADERS: &[&str] = &[
    "nearest.hlsl",
    "bilinear_sharp.hlsl",
    "bicubic_cas.hlsl",
    "spatial_easu.hlsl",
    "nis_sharpen.hlsl",
    "ls1_detail.hlsl",
    "anime4k_restore.hlsl",
    "anime4k_cnn.hlsl",
    "artcnn_c4f16.hlsl",
    "sgsr_mobile.hlsl",
    "xbr_pixel.hlsl",
    "motion_est.hlsl",
    "motion_luma.hlsl",
    "motion_smooth.hlsl",
    "motion_refine.hlsl",
    "motion_coherence.hlsl",
    "global_motion.hlsl",
    "wide_yaw.hlsl",
    "outline_classify.hlsl",
    "outline_reach.hlsl",
    "hud_panel.hlsl",
    "frame_interp.hlsl",
    "frame_diff.hlsl",
    "overlay_blend.hlsl",
    "sdr_to_scrgb.hlsl",
];

const ANIME4K_CNN_ENTRIES: &[&str] = &[
    "a4k_restore_0", "a4k_restore_1", "a4k_restore_2", "a4k_restore_3",
    "a4k_restore_4", "a4k_restore_5", "a4k_restore_6", "a4k_restore_7",
    "a4k_upscale_0", "a4k_upscale_1", "a4k_upscale_2", "a4k_upscale_3", "a4k_upscale_4",
    "a4k_upscale_5", "a4k_upscale_6", "a4k_upscale_7", "a4k_upscale_8", "a4k_resample",
];
const ARTCNN_ENTRIES: &[&str] = &[
    "artcnn_0", "artcnn_1", "artcnn_2", "artcnn_3", "artcnn_4", "artcnn_5", "artcnn_6", "artcnn_out",
];

fn find_fxc() -> PathBuf {
    if let Ok(p) = env::var("FXC_PATH") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return path;
        }
    }

    let preferred = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe");
    if preferred.is_file() {
        return preferred.to_path_buf();
    }

    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits_bin) {
        let mut candidates: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("x64").join("fxc.exe"))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        if let Some(latest) = candidates.pop() {
            return latest;
        }
    }

    PathBuf::from("fxc.exe")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=FXC_PATH");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let shader_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("shaders");
    let fxc = find_fxc();

    for shader in SHADERS {
        let src = shader_dir.join(shader);
        println!("cargo:rerun-if-changed={}", src.display());

        let stem = Path::new(shader).file_stem().unwrap().to_str().unwrap();
        // (output stem, entry point, preprocessor defines passed as /DNAME=VALUE)
        const NONE: &[(&str, &str)] = &[];
        const FAST_PLANE: &[(&str, &str)] = &[("FLOWSCALE_FAST_PLANE", "1")];
        const FAST_YAW: &[(&str, &str)] = &[("FLOWSCALE_FAST_YAW", "1")];
        let mut entries = vec![(stem, "main", NONE)];
        if stem == "global_motion" {
            entries = vec![
                ("global_motion_coarse", "coarse", NONE),
                ("global_motion_fine", "fine", NONE),
                ("global_motion_scroll_coarse", "scroll_coarse", NONE),
                ("global_motion_scroll_fine", "scroll_fine", NONE),
                ("global_motion_plane_pyramid8", "plane_pyramid8", NONE),
                ("global_motion_plane_pyramid16", "plane_pyramid16", NONE),
                ("global_motion_plane_pyramid32", "plane_pyramid32", NONE),
                ("global_motion_plane_fit", "plane_fit", NONE),
                ("global_motion_plane_fit_near", "plane_fit_near", NONE),
                ("global_motion_plane_history", "plane_history", NONE),
                ("global_motion_plane_history_scan", "plane_history_scan", NONE),
                ("global_motion_resolve", "resolve", NONE),
                ("global_motion_plane_fit_fast", "plane_fit_fast", FAST_PLANE),
                ("global_motion_resolve_fast", "resolve_fast", FAST_PLANE),
            ];
        }
        if stem == "wide_yaw" {
            entries.push(("wide_yaw_fast", "main", FAST_YAW));
        }
        if stem == "frame_interp" {
            entries.push(("frame_interp_fallback", "main", &[("OUTLINE_AXIAL_FALLBACK", "1")]));
            entries.push(("frame_interp_project_flow", "project_flow", NONE));
        }
        if stem == "hud_panel" {
            entries.push(("hud_panel_outline", "hud_outline", NONE));
        }
        if stem == "motion_est" {
            entries.push(("motion_est_full_low", "full_low", NONE));
            entries.push(("motion_est_coarse", "coarse", NONE));
            entries.push(("motion_est_coarse_layer", "coarse_layer", NONE));
        }
        // One .cso per CNN pass; the entry name doubles as the output stem (see lib.rs `cso!`).
        let cnn_entries: &[&str] = match stem {
            "anime4k_cnn" => ANIME4K_CNN_ENTRIES,
            "artcnn_c4f16" => ARTCNN_ENTRIES,
            _ => &[],
        };
        if !cnn_entries.is_empty() {
            entries = cnn_entries.iter().map(|e| (*e, *e, NONE)).collect();
        }
        for (stem, entry, defines) in entries {
            let dst = out_dir.join(format!("{stem}.cso"));
            let output = Command::new(&fxc)
                .args([
                    "/nologo",
                    "/WX",
                    "/T",
                    "cs_5_0",
                    "/E",
                    entry,
                    "/O3",
                    "/Fo",
                    dst.to_str().unwrap(),
                ])
                .args(defines.iter().map(|(name, value)| format!("/D{name}={value}")))
                .arg(src.to_str().unwrap())
                .output()
                .unwrap_or_else(|e| panic!("failed to invoke fxc ({}): {e}", fxc.display()));

            if !output.status.success() {
                panic!(
                    "fxc failed for {}:\n{}\n{}",
                    src.display(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
}
