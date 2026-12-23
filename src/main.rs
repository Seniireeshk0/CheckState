#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod art;
#[cfg(windows)]
mod diagnostics;
mod i18n;
#[cfg(windows)]
mod launcher;
mod model;
mod report;
mod smart;
#[cfg(test)]
mod tests;
mod ui;

#[cfg(windows)]
fn run(software: bool, gl: bool) -> eframe::Result<()> {
    use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
    let mut setup = WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    setup
        .instance_descriptor
        .backend_options
        .dx12
        .shader_compiler = wgpu::Dx12Compiler::Fxc;
    setup.native_adapter_selector = Some(std::sync::Arc::new(move |adapters, surface| {
        adapters
            .iter()
            .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
            .filter(|a| !software || a.get_info().device_type == wgpu::DeviceType::Cpu)
            .min_by_key(|a| match a.get_info().device_type {
                wgpu::DeviceType::IntegratedGpu => 0,
                wgpu::DeviceType::DiscreteGpu => 1,
                wgpu::DeviceType::Cpu => 3,
                _ => 2,
            })
            .cloned()
            .ok_or_else(|| "Немає доступного адаптера DirectX 12.".to_string())
    }));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000., 720.])
            .with_min_inner_size([385., 460.])
            .with_icon(app_icon()),
        renderer: if gl {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::Wgpu
        },
        wgpu_options: WgpuConfiguration {
            wgpu_setup: WgpuSetup::CreateNew(setup),
            ..Default::default()
        },
        ..Default::default()
    };
    eframe::run_native(
        "CheckState",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::home(&cc.egui_ctx)))),
    )
}
#[cfg(windows)]
fn app_icon() -> egui::IconData {
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    let points = [
        (-10.6_f32, 1.2_f32),
        (-5.0, 1.2),
        (-1.8, 7.0),
        (8.6, -7.0),
    ]
    .map(|(x, y)| egui::vec2(x, y));
    let arc_r = 17.4_f32;
    let arc_half_gap = 42_f32.to_radians();
    let dot_c = egui::vec2(11.5, -8.2);
    for y in 0..64 {
        for x in 0..64 {
            let v = egui::vec2(x as f32 - 31.5, y as f32 - 31.5);
            let a = v.angle();
            let edge = 28.05 + 1.95 * (a * 8.).cos();
            let badge_alpha = (edge + 0.6 - v.length()).clamp(0., 1.);

            let seg_d = points
                .windows(2)
                .map(|ab| {
                    let d = ab[1] - ab[0];
                    let ap = v - ab[0];
                    (ap - d * (ap.dot(d) / d.length_sq()).clamp(0., 1.)).length()
                })
                .fold(f32::INFINITY, f32::min);
            let in_c_arc = a.abs() >= arc_half_gap;
            let arc_d = if in_c_arc {
                (v.length() - arc_r).abs()
            } else {
                let p1 = egui::Vec2::angled(arc_half_gap) * arc_r;
                let p2 = egui::Vec2::angled(-arc_half_gap) * arc_r;
                (v - p1).length().min((v - p2).length())
            };
            let white_cov = (2.1 - seg_d.min(arc_d)).clamp(0., 1.);
            let dot_cov = (3.8 - (v - dot_c).length()).clamp(0., 1.);

            let mut r = 91.0_f32;
            let mut g = 64.0_f32;
            let mut b = 198.0_f32;
            r = r + (255. - r) * white_cov;
            g = g + (255. - g) * white_cov;
            b = b + (255. - b) * white_cov;
            r = r + (133. - r) * dot_cov;
            g = g + (227. - g) * dot_cov;
            b = b + (193. - b) * dot_cov;
            rgba.extend_from_slice(&[
                r.round() as u8,
                g.round() as u8,
                b.round() as u8,
                (badge_alpha * 255.).round() as u8,
            ]);
        }
    }
    egui::IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
#[cfg(windows)]
fn main() {
    use std::{os::windows::process::CommandExt, process::Command};
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
    i18n::init_from_args();
    let software = std::env::args_os().any(|a| a == "--software");
    let gl = std::env::args_os().any(|a| a == "--gl");
    let error = match std::panic::catch_unwind(|| run(software, gl)) {
        Ok(Ok(())) => return,
        Ok(Err(e)) => e.to_string(),
        Err(_) => i18n::t(
            "Внутрішня помилка графічної системи.",
            "Внутренняя ошибка графической системы.",
            "Internal graphics subsystem error.",
        )
        .into(),
    };
    // Новий процес створює новий цикл подій winit після невдалої ініціалізації GPU.
    if !gl
        && std::env::current_exe()
            .and_then(|p| {
                Command::new(p)
                    .args(std::env::args_os().skip(1).filter(|s| s != "--software"))
                    .arg(if software { "--gl" } else { "--software" })
                    .creation_flags(0x08000000)
                    .spawn()
            })
            .is_ok()
    {
        return;
    }
    let message = format!(
        "{}\n\n{error}\0",
        i18n::t(
            "Не вдалося відкрити вікно. Перевірте доступність DirectX 12, WARP або OpenGL.",
            "Не удалось открыть окно. Проверьте доступность DirectX 12, WARP или OpenGL.",
            "Failed to open window. Check DirectX 12, WARP, or OpenGL availability.",
        )
    )
    .encode_utf16()
    .collect::<Vec<_>>();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            windows_sys::w!("CheckState"),
            MB_ICONERROR,
        );
    }
}
#[cfg(not(windows))]
fn main() {
    i18n::init_from_args();
    eprintln!(
        "{}",
        i18n::t(
            "Для діагностики потрібна Windows 10 або 11.",
            "Для диагностики требуется Windows 10 или 11.",
            "Windows 10 or 11 is required for diagnostics.",
        )
    );
}
