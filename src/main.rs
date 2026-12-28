#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use dq6_bcan_gui::{Mode, convert_file, default_output};
use eframe::egui;
use std::{path::PathBuf, sync::mpsc};

#[derive(Default)]
struct App {
    source: Option<PathBuf>,
    output: Option<PathBuf>,
    mode: Mode,
    accepted: bool,
    status: String,
    pending: Option<mpsc::Receiver<Result<String, String>>>,
}

fn setup_fonts(ctx: &egui::Context) {
    // Load an installed CJK font; no system font is redistributed.
    let candidates = [
        "C:/Windows/Fonts/msjh.ttc",
        "C:/Windows/Fonts/mingliu.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ];
    for path in candidates {
        if let Ok(data) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), egui::FontData::from_owned(data).into());
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, "cjk".into());
            }
            ctx.set_fonts(fonts);
            break;
        }
    }
}

impl App {
    fn select(&mut self, path: PathBuf) {
        self.output = Some(default_output(&path));
        self.source = Some(path);
        self.status.clear();
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.status = result.unwrap_or_else(|e| format!("轉換失敗：{e}"));
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.status = "轉換工作意外結束。".into();
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
        }
        let busy = self.pending.is_some();
        if !busy
            && let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.select(path);
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(12.0);
            ui.heading("DQ6 / BCAN ROM 轉檔工具");
            ui.label("加入 512 Bytes Copier Header · 原始檔案內容完整保留");
            ui.separator();
            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.mode, Mode::Dq6, "DQ6 驗證模式（建議）");
                    ui.selectable_value(&mut self.mode, Mode::Generic, "通用加標頭模式");
                });
                if self.mode == Mode::Dq6 {
                    ui.label("僅接受 No-Intro 標準日版 DQ6，驗證來源與輸出的完整 SHA-256。");
                } else {
                    ui.colored_label(
                        egui::Color32::from_rgb(210, 140, 30),
                        "通用模式只附加固定標頭，不保證其他 ROM 的相容性。",
                    );
                    ui.label("固定內容：00 02 30，後接 509 個 00；不是依遊戲容量自動產生的標頭。");
                    ui.checkbox(
                        &mut self.accepted,
                        "我了解這組標頭僅對 DQ6 完成驗證，其他 ROM 可能無法使用。",
                    );
                }
                ui.add_space(12.0);
                if ui.button("1. 選擇來源 ROM…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("ROM", &["sfc", "smc", "fig", "swc", "rom", "bin"])
                        .add_filter("所有檔案", &["*"])
                        .pick_file()
                {
                    self.select(path);
                }
                ui.label(
                    self.source
                        .as_ref()
                        .map_or("也可以將 ROM 拖入視窗。".into(), |p| {
                            p.display().to_string()
                        }),
                );
                if ui
                    .add_enabled(self.source.is_some(), egui::Button::new("2. 選擇儲存位置…"))
                    .clicked()
                {
                    let mut dialog = rfd::FileDialog::new().add_filter("SMC", &["smc"]);
                    if let Some(path) = &self.output {
                        if let Some(parent) = path.parent() {
                            dialog = dialog.set_directory(parent);
                        }
                        if let Some(name) = path.file_name() {
                            dialog = dialog.set_file_name(name.to_string_lossy());
                        }
                    }
                    if let Some(path) = dialog.save_file() {
                        self.output = Some(path);
                    }
                }
                ui.label(
                    self.output
                        .as_ref()
                        .map_or("尚未選擇輸出位置。".into(), |p| {
                            p.display().to_string()
                        }),
                );
                ui.add_space(12.0);
                let ready = self.source.is_some()
                    && self.output.is_some()
                    && (self.mode == Mode::Dq6 || self.accepted);
                if ui
                    .add_enabled(
                        ready,
                        egui::Button::new("3. 驗證並轉換").min_size(egui::vec2(180.0, 36.0)),
                    )
                    .clicked()
                {
                    let source = self.source.clone().unwrap();
                    let output = self.output.clone().unwrap();
                    let mode = self.mode;
                    let (tx, rx) = mpsc::channel();
                    self.pending = Some(rx);
                    self.status = "正在驗證並轉換…".into();
                    let repaint = ctx.clone();
                    std::thread::spawn(move || {
                        let result = convert_file(&source, &output, mode).map(|r| {
                            format!(
                                "轉換成功！\n檔案：{}\n容量：{} Bytes\nSHA-256：{}",
                                output.display(),
                                r.size,
                                r.sha256
                            )
                        });
                        let _ = tx.send(result);
                        repaint.request_repaint();
                    });
                }
            });
            if busy {
                ui.spinner();
            }
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(&self.status);
            });
            ui.label("不覆蓋既有檔案。來源上限 256 MiB。請使用合法取得的 ROM。");
            ui.hyperlink_to(
                "專案說明與驗證範圍",
                "https://github.com/enixrk3288/dq6-bcan-compatibility",
            );
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "DQ6 BCAN 轉檔工具",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([740.0, 560.0])
                .with_min_inner_size([640.0, 500.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::<App>::default())
        }),
    )
}
