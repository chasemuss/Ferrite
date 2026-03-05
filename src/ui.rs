use crate::app::App;
use eframe::egui;
use egui_commonmark::CommonMarkViewer;
use std::path::PathBuf;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.title()));

        self.show_menu_bar(ctx);
        self.show_status_bar(ctx);
        self.show_file_tree(ctx);    // left panel — must come before preview + editor
        self.show_preview_panel(ctx);
        self.show_editor(ctx);
    }
}

impl App {
    // ── Shortcuts ─────────────────────────────────────────────────────────────

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let ctrl = ctx.input(|i| i.modifiers.ctrl || i.modifiers.mac_cmd);
        if !ctrl {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::O)) {
            self.open_file();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::S)) {
            if ctx.input(|i| i.modifiers.shift) {
                self.save_file_as();
            } else {
                self.save_file();
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::P)) {
            self.show_preview = !self.show_preview;
        }
    }

    // ── Menu Bar ──────────────────────────────────────────────────────────────

    fn show_menu_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open Vault…  Ctrl+Shift+O").clicked() {
                        ui.close_menu();
                        self.open_vault();
                    }
                    ui.separator();
                    if ui.button("Open…        Ctrl+O").clicked() {
                        ui.close_menu();
                        self.open_file();
                    }
                    if ui.button("Save            Ctrl+S").clicked() {
                        ui.close_menu();
                        self.save_file();
                    }
                    if ui.button("Save As…   Ctrl+Shift+S").clicked() {
                        ui.close_menu();
                        self.save_file_as();
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("View", |ui| {
                    let label = if self.show_preview {
                        "Hide Preview   Ctrl+P"
                    } else {
                        "Show Preview  Ctrl+P"
                    };
                    if ui.button(label).clicked() {
                        ui.close_menu();
                        self.show_preview = !self.show_preview;
                    }
                });
            });
        });
    }

    // ── Status Bar ────────────────────────────────────────────────────────────

    fn show_status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let path_str = self
                    .file_path
                    .as_ref()
                    .and_then(|p| p.to_str())
                    .unwrap_or("No file open");
                ui.label(path_str);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let words = self.content.split_whitespace().count();
                    let chars = self.content.len();
                    ui.label(format!("{words} words  {chars} chars"));
                });
            });
        });
    }

    // ── File Tree ─────────────────────────────────────────────────────────────

    fn show_file_tree(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("file_tree")
            .resizable(true)
            .default_width(220.0)
            .min_width(120.0)
            .show(ctx, |ui| {
                // Header row with vault name and refresh button
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    let vault_label = self
                        .vault_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("No Vault");
                    ui.label(
                        egui::RichText::new(vault_label)
                            .small()
                            .color(ui.visuals().weak_text_color()),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("⟳")
                            .on_hover_text("Refresh")
                            .clicked()
                        {
                            self.refresh_vault_files();
                        }
                        if ui
                            .small_button("📂")
                            .on_hover_text("Open Vault")
                            .clicked()
                        {
                            self.open_vault();
                        }
                    });
                });
                ui.separator();

                // No vault open yet
                if self.vault_path.is_none() {
                    ui.add_space(8.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Open a vault folder\nto browse files.")
                                .small()
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                    return;
                }

                // File list
                let vault_path = self.vault_path.clone().unwrap();
                let vault_files = self.vault_files.clone();

                // Collect the file to load outside the loop to avoid borrow issues
                let mut file_to_load: Option<PathBuf> = None;
                let mut last_dir: Option<PathBuf> = None;

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for path in &vault_files {
                            // Show a directory label whenever we enter a new folder
                            let parent = path.parent().map(|p| p.to_path_buf());
                            if parent != last_dir {
                                if let Some(ref dir) = parent {
                                    // Relative dir label
                                    let rel = dir
                                        .strip_prefix(&vault_path)
                                        .unwrap_or(dir);
                                    let dir_str = rel.to_string_lossy();
                                    if !dir_str.is_empty() {
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(format!("📁 {dir_str}"))
                                                .small()
                                                .color(ui.visuals().weak_text_color()),
                                        );
                                    }
                                }
                                last_dir = parent;
                            }

                            // File entry
                            let file_name = path
                                .file_stem()
                                .and_then(|n| n.to_str())
                                .unwrap_or("?");

                            let is_active = self.file_path.as_deref() == Some(path.as_path());

                            let indent = if path.parent().map(|p| p != vault_path).unwrap_or(false) {
                                12.0
                            } else {
                                4.0
                            };

                            ui.horizontal(|ui| {
                                ui.add_space(indent);
                                let label = egui::SelectableLabel::new(is_active, file_name);
                                if ui.add(label).clicked() {
                                    file_to_load = Some(path.clone());
                                }
                            });
                        }
                    });

                if let Some(path) = file_to_load {
                    self.load_file(path);
                }
            });
    }

    // ── Preview Panel ─────────────────────────────────────────────────────────

    fn show_preview_panel(&mut self, ctx: &egui::Context) {
        if !self.show_preview {
            return;
        }

        egui::SidePanel::right("preview_panel")
            .resizable(true)
            .default_width(520.0)
            .min_width(200.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Preview")
                            .small()
                            .color(ui.visuals().weak_text_color()),
                    );
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(8.0);
                        let content = self.content.clone();
                        CommonMarkViewer::new().show(ui, &mut self.cache, &content);
                        ui.add_space(8.0);
                    });
            });
    }

    // ── Editor ────────────────────────────────────────────────────────────────

    fn show_editor(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let before = self.content.clone();

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(&mut self.content)
                            .font(egui::FontId::monospace(15.0))
                            .desired_rows(30)
                            .lock_focus(true)
                            .margin(egui::vec2(12.0, 12.0)),
                    );
                });

            if self.content != before {
                self.dirty = true;
            }
        });
    }
}