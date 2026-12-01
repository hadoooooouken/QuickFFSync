#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[allow(dead_code)] // Wired into app.rs in Phase 3
pub mod config;
#[allow(dead_code)] // Wired into app.rs in Phase 3
pub mod core;
pub mod ui;

use eframe::egui;
use ui::{
    dialogs::{Dialog, Kind, Outcome},
    theme::{colors, dimensions},
    widgets::{
        ButtonKind, EntryStyle, PresetItem, bold_button, button, cell, checkbox, checkbox_enabled,
        colored_label, cross_button, file_drag_drop_overlay, handle_dropped_files, label,
        option_menu, place, preset_menu, progress_bar, radio_value, reset_button, row,
        section_frame, sub_rect, text_checkbox, trim_slider,
    },
};

/// Main window title.
pub const WINDOW_TITLE: &str = concat!("QuickFFSync ", env!("CARGO_PKG_VERSION"));

/// Title bar / taskbar icon: the 32x32 entry of `qff.ico` (the same file `build.rs`
/// embeds into the exe). That entry is an uncompressed 32bpp BMP: BGRA rows, bottom-up.
pub fn window_icon() -> egui::IconData {
    const ICO: &[u8] = include_bytes!("../qff.ico");
    const SIZE: usize = 32;
    let u16_at = |o: usize| u16::from_le_bytes([ICO[o], ICO[o + 1]]) as usize;
    let u32_at = |o: usize| u32::from_le_bytes([ICO[o], ICO[o + 1], ICO[o + 2], ICO[o + 3]]) as usize;

    let entry = (0..u16_at(4)).map(|i| 6 + 16 * i).find(|&e| {
        ICO[e] as usize == SIZE && ICO[e + 1] as usize == SIZE && u16_at(e + 6) == 32
    });
    let Some(entry) = entry else {
        return egui::IconData::default();
    };
    // Image data starts with a BITMAPINFOHEADER whose first field is its own size
    let bmp = u32_at(entry + 12);
    let pixels = bmp + u32_at(bmp);

    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for row in (0..SIZE).rev() {
        for &[b, g, r, a] in ICO[pixels + row * SIZE * 4..][..SIZE * 4].as_chunks::<4>().0 {
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    egui::IconData { rgba, width: SIZE as u32, height: SIZE as u32 }
}

/// Renderer setup: Vulkan only when a Vulkan adapter exists, otherwise D3D12. With both
/// backends enabled, wgpu loads both user-mode drivers while enumerating adapters and
/// keeps them resident (~30 MB more private memory), although only one of them renders.
/// `WGPU_BACKEND` still overrides the choice.
fn wgpu_setup() -> eframe::egui_wgpu::WgpuSetup {
    use eframe::wgpu::Backends;
    use std::task::{Context, Poll, Waker};

    let mut setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    if Backends::from_env().is_none() {
        let probe = eframe::wgpu::Instance::new(eframe::wgpu::InstanceDescriptor {
            backends: Backends::VULKAN,
            ..eframe::wgpu::InstanceDescriptor::new_without_display_handle()
        });
        // Native adapter enumeration completes synchronously
        let enumerate = std::pin::pin!(probe.enumerate_adapters(Backends::VULKAN));
        let vulkan = matches!(
            enumerate.poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(adapters) if !adapters.is_empty()
        );
        setup.instance_descriptor.backends = if vulkan { Backends::VULKAN } else { Backends::DX12 };
    }
    setup.into()
}

struct QuickFfsyncApp {
    entry_active: String,
    entry_disabled: String,
    icq: bool,
    disabled_chk: bool,
    codec: String,
    preset: String,
    preset_id: String,
    presets: Vec<PresetItem>,
    section_open: bool,
    trim_start: f32,
    trim_end: f32,
    dialog: Option<Dialog<()>>,
}

impl Default for QuickFfsyncApp {
    fn default() -> Self {
        Self {
            entry_active: String::new(),
            entry_disabled: "auto".to_owned(),
            icq: true,
            disabled_chk: false,
            codec: "hevc".to_owned(),
            preset: "medium".to_owned(),
            preset_id: "vfx/old_crt_tv".to_owned(),
            presets: vec![
                PresetItem {
                    id: "audio/downmix_to_mono".to_owned(),
                    group: "audio".to_owned(),
                    name: "downmix_to_mono".to_owned(),
                },
                PresetItem {
                    id: "vfx/old_crt_tv".to_owned(),
                    group: "vfx".to_owned(),
                    name: "old_crt_tv".to_owned(),
                },
                PresetItem {
                    id: "video/force_10bit".to_owned(),
                    group: "video".to_owned(),
                    name: "force_10bit".to_owned(),
                },
            ],
            section_open: true,
            trim_start: 0.15,
            trim_end: 0.85,
            dialog: None,
        }
    }
}

impl eframe::App for QuickFfsyncApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Some(paths) = handle_dropped_files(ui.ctx()) {
            self.entry_active = paths[0].display().to_string();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            let h = dimensions::WIDGET_HEIGHT;
            let r = row(ui, h);
            place(ui, cell(r, 16.0, 260.0), |ui| {
                ui.heading(WINDOW_TITLE);
            });
            place(ui, cell(r, 300.0, 200.0), |ui| {
                colored_label(ui, "Phase 1 — Design System", colors::PLACEHOLDER);
            });

            ui.add_space(6.0);
            let r = row(ui, h);
            place(ui, cell(r, 16.0, 100.0), |ui| label(ui, "Input File:"));
            place(ui, cell(r, 120.0, 350.0), |ui| {
                ui::widgets::entry(
                    ui,
                    "preview_active",
                    egui::vec2(350.0, h),
                    &mut self.entry_active,
                    EntryStyle { placeholder: "Select or drop video file...", ..Default::default() },
                );
            });
            place(ui, cell(r, 480.0, 140.0), |ui| {
                if button(ui, egui::vec2(140.0, h), "Open Modal", ButtonKind::Accent).clicked() {
                    self.dialog = Some(Dialog::new(
                        Kind::Prompt,
                        "Save Preset",
                        "Enter a preset name (e.g. group/name):",
                        (),
                    ));
                }
            });
            place(ui, cell(r, 630.0, 140.0), |ui| {
                let _ = button(ui, egui::vec2(140.0, h), "Secondary", ButtonKind::Secondary);
            });

            ui.add_space(6.0);
            let r = row(ui, h);
            place(ui, cell(r, 16.0, 100.0), |ui| label(ui, "Disabled:"));
            place(ui, cell(r, 120.0, 120.0), |ui| {
                ui::widgets::entry(
                    ui,
                    "preview_disabled",
                    egui::vec2(120.0, h),
                    &mut self.entry_disabled,
                    EntryStyle { centered: true, disabled: true, ..Default::default() },
                );
            });
            place(ui, cell(r, 260.0, 90.0), |ui| {
                let _ = button(ui, egui::vec2(90.0, h), "Cancel", ButtonKind::Red);
            });
            place(ui, cell(r, 360.0, 90.0), |ui| {
                let _ = button(ui, egui::vec2(90.0, h), "Resume", ButtonKind::Orange);
            });
            place(ui, cell(r, 460.0, 90.0), |ui| {
                let _ = button(ui, egui::vec2(90.0, h), "Disabled", ButtonKind::Disabled);
            });
            place(ui, cell(r, 560.0, 28.0), |ui| {
                let _ = cross_button(ui, egui::vec2(28.0, h), ButtonKind::Red);
            });

            ui.add_space(6.0);
            let r = row(ui, h);
            place(ui, cell(r, 16.0, 220.0), |ui| {
                checkbox(ui, &mut self.icq, "Intelligent Constant Quality");
            });
            place(ui, cell(r, 250.0, 140.0), |ui| {
                checkbox_enabled(ui, &mut self.disabled_chk, "Disabled (VP9)", false);
            });
            for (i, (val, text)) in
                [("hevc", "HEVC"), ("h264", "H.264"), ("av1", "AV1"), ("vp9", "VP9")]
                    .into_iter()
                    .enumerate()
            {
                place(ui, cell(r, 410.0 + i as f32 * 90.0, 85.0), |ui| {
                    radio_value(ui, &mut self.codec, val, text);
                });
            }

            ui.add_space(6.0);
            let r = row(ui, h);
            place(ui, cell(r, 16.0, 260.0), |ui| {
                text_checkbox(ui, &mut self.section_open, "Additional Options");
            });

            if self.section_open {
                ui.add_space(4.0);
                let frame = section_frame(ui, 16.0, 754.0, 140.0);
                place(ui, sub_rect(frame, 12.0, 12.0, 680.0, 30.0), |ui| {
                    trim_slider(ui, egui::vec2(680.0, 30.0), &mut self.trim_start, &mut self.trim_end);
                });
                place(ui, sub_rect(frame, 704.0, 12.0, 30.0, 30.0), |ui| {
                    if reset_button(ui, egui::vec2(30.0, 30.0)).clicked() {
                        self.trim_start = 0.0;
                        self.trim_end = 1.0;
                    }
                });
                place(ui, sub_rect(frame, 12.0, 56.0, 160.0, h), |ui| {
                    option_menu(
                        ui,
                        "preset_opt",
                        160.0,
                        &mut self.preset,
                        &["auto", "veryslow", "slower", "slow", "medium", "fast", "faster", "veryfast"],
                        true,
                    );
                });
                place(ui, sub_rect(frame, 190.0, 56.0, 220.0, h), |ui| {
                    preset_menu(ui, "custom_preset", 220.0, &mut self.preset_id, &self.presets, true);
                });
                place(ui, sub_rect(frame, 12.0, 102.0, 722.0, 12.0), |ui| {
                    progress_bar(ui, 722.0, 0.65);
                });
            }

            ui.add_space(10.0);
            let r = row(ui, dimensions::BIG_BUTTON_HEIGHT);
            place(ui, cell(r, 16.0, 754.0), |ui| {
                let _ = bold_button(
                    ui,
                    egui::vec2(754.0, dimensions::BIG_BUTTON_HEIGHT),
                    "Convert",
                    ButtonKind::Accent,
                );
            });

            if let Some(dialog) = &mut self.dialog
                && let Some(outcome) = dialog.show(ui)
            {
                if let Outcome::Accepted(text) = outcome
                    && !text.is_empty()
                {
                    self.entry_active = text;
                }
                self.dialog = None;
            }
        });

        file_drag_drop_overlay(ui.ctx(), "Drop media file here");
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            // With vsync, every repaint blocks in present() for up to a frame. eframe
            // repaints on each WM_MOVE, so inside Windows' modal move loop that makes
            // window dragging stutter. Falls back Immediate -> Mailbox -> Fifo.
            surface: eframe::egui_wgpu::SurfaceConfig {
                present_mode: eframe::wgpu::PresentMode::AutoNoVsync,
                ..eframe::egui_wgpu::SurfaceConfig::LOW_LATENCY
            },
            wgpu_setup: wgpu_setup(),
            ..Default::default()
        },
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 700.0])
            .with_maximize_button(false)
            .with_title(WINDOW_TITLE)
            .with_icon(window_icon()),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "QuickFFSync",
        native_options,
        Box::new(|cc| {
            ui::theme::apply_theme(&cc.egui_ctx);
            Ok(Box::new(QuickFfsyncApp::default()))
        }),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn window_icon_is_decoded_from_qff_ico() {
        let icon = super::window_icon();
        assert_eq!((icon.width, icon.height), (32, 32));
        assert_eq!(icon.rgba.len(), 32 * 32 * 4);
        assert!(icon.rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 255), "icon has opaque pixels");
    }
}
