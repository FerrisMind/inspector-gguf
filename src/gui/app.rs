//! Main application struct and eframe::App implementation.
//!
//! This module contains the [`GgufApp`] struct which serves as the central orchestrator
//! for all GUI functionality in the Inspector GGUF application. It implements the
//! [`eframe::App`] trait to integrate with the egui framework and manages application
//! state, user interactions, and rendering coordination.
//!
//! # Architecture
//!
//! The [`GgufApp`] follows a centralized state management pattern where all application
//! state is contained within a single struct. This approach simplifies state management
//! and ensures consistent data flow throughout the application.
//!
//! ## Key Responsibilities
//!
//! - **State Management**: Maintains all application state including metadata via [`MetadataEntry`], UI state, and settings
//! - **Event Handling**: Processes user interactions and system events through [`eframe::egui`] integration
//! - **Rendering Coordination**: Orchestrates the rendering of different UI panels using [`crate::gui::panels`] functions
//! - **Async Operations**: Manages background file loading via [`crate::gui::loader::load_gguf_metadata_async`] and update checking through [`crate::gui::updater::check_for_updates`]
//! - **Localization**: Integrates with [`crate::localization::LocalizationManager`] for multi-language support
//!
//! # Usage
//!
//! The application is typically created and run through the eframe framework:
//!
//! ```rust
//! use inspector_gguf::gui::GgufApp;
//! use eframe::NativeOptions;
//!
//! let app = GgufApp::default();
//! let options = NativeOptions::default();
//! # // Note: This example doesn't actually run to avoid blocking tests
//! # let _ = (app, options);
//! // eframe::run_native("Inspector GGUF", options, Box::new(|_cc| Box::new(app)));
//! ```

use crate::gui::layout::{get_adaptive_font_size, get_sidebar_width};
use crate::gui::loader::{LoadingResult, MetadataEntry};
use crate::gui::panels::dialogs;
use crate::gui::theme::{
    GADGET_YELLOW, INSPECTOR_BLUE, TECH_GRAY, apply_inspector_theme, load_custom_font,
};
use crate::gui::updater::check_for_updates;
use crate::localization::{LanguageProvider, LocalizationManager};
use eframe::egui;
use rfd;
use std::sync::{Arc, Mutex};

/// Main application struct that orchestrates all GUI functionality.
///
/// [`GgufApp`] serves as the central state container and event coordinator for the
/// Inspector GGUF application. It implements [`eframe::App`] to integrate with the
/// egui framework and manages all aspects of the user interface and application logic.
///
/// # Fields
///
/// ## Core Data
/// - `metadata`: Currently loaded GGUF metadata entries
/// - `filter`: Text filter for metadata display
///
/// ## Loading State
/// - `loading`: Whether a file is currently being loaded
/// - `loading_progress`: Shared progress indicator for async operations
/// - `loading_result`: Shared result container for async loading
///
/// ## UI State
/// - `show_settings`: Whether the settings dialog is visible
/// - `show_about`: Whether the about dialog is visible
/// - `selected_*`: Currently selected content for right-side panels
///
/// ## Services
/// - `update_status`: Current update check status message from [`crate::gui::updater::check_for_updates`]
/// - `localization_manager`: Handles multi-language support via [`crate::localization::LocalizationManager`]
///
/// # Examples
///
/// ## Creating a new application instance
///
/// ```rust
/// use inspector_gguf::gui::GgufApp;
///
/// let app = GgufApp::default();
/// assert!(app.metadata.is_empty());
/// assert!(!app.loading);
/// ```
///
/// ## Accessing localization
///
/// ```rust
/// use inspector_gguf::gui::GgufApp;
/// use inspector_gguf::localization::LanguageProvider;
///
/// let app = GgufApp::default();
/// let title = app.t("app.title");
/// assert!(!title.is_empty());
/// ```
///
/// See also [`crate::localization::LocalizationManager`] for direct localization management,
/// [`crate::localization::Language`] for supported languages, and [`crate::gui::loader::MetadataEntry`]
/// for the metadata structure used in the application.
pub struct GgufApp {
    /// Currently loaded GGUF metadata entries for display and interaction.
    pub metadata: Vec<MetadataEntry>,
    /// Current filter text for searching through metadata keys and values.
    pub filter: String,
    /// Flag indicating whether a file loading operation is currently in progress.
    pub loading: bool,
    /// Shared progress indicator for async file loading operations (0.0 to 1.0).
    pub loading_progress: Arc<Mutex<f32>>,
    /// Shared result container for async loading operations.
    pub loading_result: LoadingResult,
    /// Flag controlling the visibility of the settings dialog window.
    pub show_settings: bool,
    /// Flag controlling the visibility of the about dialog window.
    pub show_about: bool,
    /// Currently selected chat template content for right-side panel display.
    pub selected_chat_template: Option<String>,
    /// Currently selected GGML tokens content for right-side panel display.
    pub selected_ggml_tokens: Option<String>,
    /// Currently selected GGML merges content for right-side panel display.
    pub selected_ggml_merges: Option<String>,
    /// Current status message from update checking operations.
    pub update_status: Option<String>,
    /// Localization manager for multi-language support and text translation.
    pub localization_manager: LocalizationManager,
}

impl Default for GgufApp {
    fn default() -> Self {
        let localization_manager = LocalizationManager::new().unwrap_or_else(|e| {
            eprintln!("Warning: Failed to initialize localization manager: {}", e);
            LocalizationManager::default()
        });

        Self {
            metadata: Vec::new(),
            filter: String::new(),
            loading: false,
            loading_progress: Arc::new(Mutex::new(0.0)),
            loading_result: Arc::new(Mutex::new(None)),
            show_settings: false,
            show_about: false,
            selected_chat_template: None,
            selected_ggml_tokens: None,
            selected_ggml_merges: None,
            update_status: None,
            localization_manager,
        }
    }
}

impl eframe::App for GgufApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        puffin::GlobalProfiler::lock().new_frame();

        // Load custom font and apply theme
        load_custom_font(ctx);
        apply_inspector_theme(ctx);

        // Update loading progress
        let current_progress = if let Ok(progress) = self.loading_progress.try_lock() {
            *progress
        } else {
            0.0
        };

        // Handle loading completion
        if self.loading {
            if current_progress < 0.0 {
                self.loading = false; // Error
            } else if current_progress >= 1.0 {
                // Check loading result
                if let Ok(mut result) = self.loading_result.try_lock()
                    && let Some(load_result) = result.take()
                {
                    self.loading = false;
                    match load_result {
                        Ok(metadata) => {
                            self.metadata = metadata
                                .into_iter()
                                .map(|(key, display_value, full_value)| MetadataEntry {
                                    key,
                                    display_value,
                                    full_value,
                                })
                                .collect();
                        }
                        Err(e) => {
                            eprintln!(
                                "{}",
                                self.t_with_args("messages.parsing_error", &[&e.to_string()])
                            );
                        }
                    }
                }
            }
        }

        // Pre-compute translation strings to avoid borrowing issues
        let t_chat_template = self.t("panels.chat_template");
        let t_ggml_tokens = self.t("panels.ggml_tokens");
        let t_ggml_merges = self.t("panels.ggml_merges");

        // Render right-side panels for special content
        dialogs::render_right_side_panels(
            ui,
            &mut self.selected_chat_template,
            &mut self.selected_ggml_tokens,
            &mut self.selected_ggml_merges,
            &t_chat_template,
            &t_ggml_tokens,
            &t_ggml_merges,
        );

        // Render sidebar panel using the dedicated function
        egui::Panel::left("inspector_toolkit")
            .resizable(false)
            .exact_size(get_sidebar_width(ctx))
            .show(ui, |ui| {
                // Render sidebar directly to avoid borrowing issues
                // Add top spacing
                ui.add_space(get_adaptive_font_size(16.0, ctx));

                // Add scroll area for content
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        let button_width = get_sidebar_width(ctx) - 20.0;
                        let primary_height = get_adaptive_font_size(40.0, ctx);
                        let secondary_height = get_adaptive_font_size(32.0, ctx);

                        // Files section
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {}",
                                egui_phosphor::regular::FOLDERS,
                                self.t("sidebar.files")
                            ))
                            .size(get_adaptive_font_size(18.0, ctx))
                            .color(GADGET_YELLOW)
                            .strong(),
                        );
                        ui.separator();

                        // Load button
                        let load_text = format!(
                            "{} {}",
                            egui_phosphor::regular::FOLDER_OPEN,
                            self.t("buttons.load")
                        );
                        let load_button = egui::Button::new(
                            egui::RichText::new(load_text)
                                .size(get_adaptive_font_size(18.0, ctx))
                                .strong()
                                .color(GADGET_YELLOW),
                        )
                        .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 12))
                        .stroke(egui::Stroke::new(1.0, TECH_GRAY))
                        .corner_radius(egui::CornerRadius::same(8))
                        .wrap();

                        if ui
                            .add_sized([button_width, primary_height], load_button)
                            .clicked()
                            && !self.loading
                            && let Some(path) = rfd::FileDialog::new().pick_file()
                        {
                            self.loading = true;
                            *self.loading_progress.lock().unwrap() = 0.0;
                            *self.loading_result.lock().unwrap() = None;

                            let progress_clone = Arc::clone(&self.loading_progress);
                            let result_clone = Arc::clone(&self.loading_result);
                            crate::gui::loader::load_gguf_metadata_async(
                                path,
                                progress_clone,
                                result_clone,
                            );
                        }

                        // Clear button
                        let clear_text = format!(
                            "{} {}",
                            egui_phosphor::regular::BROOM,
                            self.t("buttons.clear")
                        );
                        let clear_button = egui::Button::new(
                            egui::RichText::new(clear_text).size(get_adaptive_font_size(16.0, ctx)),
                        )
                        .min_size(egui::vec2(button_width, secondary_height))
                        .corner_radius(egui::CornerRadius::same(8))
                        .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 10))
                        .stroke(egui::Stroke::new(1.0, TECH_GRAY));

                        if ui.add(clear_button).clicked() {
                            self.metadata.clear();
                        }

                        ui.add_space(get_adaptive_font_size(12.0, ctx));

                        // Export section
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {}",
                                egui_phosphor::regular::EXPORT,
                                self.t("sidebar.export")
                            ))
                            .size(get_adaptive_font_size(18.0, ctx))
                            .color(GADGET_YELLOW)
                            .strong(),
                        );
                        ui.separator();

                        if self.metadata.is_empty() {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    egui_phosphor::regular::INFO,
                                    self.t("messages.export_hint")
                                ))
                                .size(get_adaptive_font_size(13.0, ctx))
                                .color(TECH_GRAY),
                            );
                        } else {
                            let label = egui::RichText::new(format!(
                                "{} {}",
                                egui_phosphor::regular::EXPORT,
                                self.t("buttons.export")
                            ))
                            .size(get_adaptive_font_size(16.0, ctx))
                            .strong()
                            .color(GADGET_YELLOW);

                            ui.scope(|ui| {
                                ui.set_min_width(button_width);
                                let mut style = ui.style().as_ref().clone();
                                style.spacing.button_padding = egui::vec2(12.0, 8.0);
                                let inactive_fill =
                                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 10);
                                let hover_fill =
                                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20);
                                let active_fill =
                                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16);
                                let stroke = egui::Stroke::new(1.0, TECH_GRAY);
                                style.visuals.widgets.inactive.corner_radius =
                                    egui::CornerRadius::same(8);
                                style.visuals.widgets.hovered.corner_radius =
                                    egui::CornerRadius::same(8);
                                style.visuals.widgets.active.corner_radius =
                                    egui::CornerRadius::same(8);
                                style.visuals.widgets.inactive.bg_fill = inactive_fill;
                                style.visuals.widgets.hovered.bg_fill = hover_fill;
                                style.visuals.widgets.active.bg_fill = active_fill;
                                style.visuals.widgets.inactive.bg_stroke = stroke;
                                style.visuals.widgets.hovered.bg_stroke = stroke;
                                style.visuals.widgets.active.bg_stroke = stroke;

                                ui.scope(|ui| {
                                    ui.set_style(style);
                                    ui.menu_button(label, |ui| {
                                        ui.set_min_width(button_width);

                                        if ui
                                            .button(format!("{} {}", egui_phosphor::regular::FILE_CSV, self.t("export.csv")))
                                            .clicked()
                                            && let Some(path) = rfd::FileDialog::new().save_file()
                                            && let Err(e) = crate::gui::export::export_csv(&self.metadata.iter().map(|entry| (&entry.key, &entry.display_value)).collect::<Vec<_>>(), &path)
                                        {
                                            eprintln!("{}", self.t_with_args("messages.export_failed", &[&e.to_string()]));
                                            ui.close();
                                        } else if ui
                                            .button(format!("{} {}", egui_phosphor::regular::FILE_CODE, self.t("export.yaml")))
                                            .clicked()
                                            && let Some(path) = rfd::FileDialog::new().save_file()
                                            && let Err(e) = crate::gui::export::export_yaml(&self.metadata.iter().map(|entry| (&entry.key, &entry.display_value)).collect::<Vec<_>>(), &path)
                                        {
                                            eprintln!("{}", self.t_with_args("messages.export_failed", &[&e.to_string()]));
                                            ui.close();
                                        } else if ui
                                            .button(format!("{} {}", egui_phosphor::regular::FILE_MD, self.t("export.markdown")))
                                            .clicked()
                                            && let Some(path) = rfd::FileDialog::new().save_file()
                                            && let Err(e) = crate::gui::export::export_markdown_to_file(&self.metadata.iter().map(|entry| (&entry.key, &entry.display_value)).collect::<Vec<_>>(), &path)
                                        {
                                            eprintln!("{}", self.t_with_args("messages.export_failed", &[&e.to_string()]));
                                            ui.close();
                                        } else if ui
                                            .button(format!("{} {}", egui_phosphor::regular::FILE_HTML, self.t("export.html")))
                                            .clicked()
                                            && let Some(path) = rfd::FileDialog::new().save_file()
                                            && let Err(e) = crate::gui::export::export_html_to_file(&self.metadata.iter().map(|entry| (&entry.key, &entry.display_value)).collect::<Vec<_>>(), &path)
                                        {
                                            eprintln!("{}", self.t_with_args("messages.export_failed", &[&e.to_string()]));
                                            ui.close();
                                        } else if ui
                                            .button(format!("{} {}", egui_phosphor::regular::FILE_PDF, self.t("export.pdf")))
                                            .clicked()
                                            && let Some(path) = rfd::FileDialog::new().save_file()
                                            && let Err(e) = {
                                                let md = crate::gui::export::export_markdown(&self.metadata.iter().map(|entry| (&entry.key, &entry.display_value)).collect::<Vec<_>>());
                                                crate::gui::export::export_pdf_from_markdown(&md, &path)
                                            }
                                        {
                                            eprintln!("{}", self.t_with_args("messages.export_failed", &[&e.to_string()]));
                                            ui.close();
                                        }
                                    });
                                });
                            });
                        }

                        ui.add_space(get_adaptive_font_size(12.0, ctx));

                        // Settings section
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {}",
                                egui_phosphor::regular::GEAR_SIX,
                                self.t("sidebar.settings")
                            ))
                            .size(get_adaptive_font_size(18.0, ctx))
                            .color(GADGET_YELLOW)
                            .strong(),
                        );
                        ui.separator();

                        let secondary_button = |icon, text: String| {
                            egui::Button::new(
                                egui::RichText::new(format!("{} {}", icon, text))
                                    .size(get_adaptive_font_size(16.0, ctx)),
                            )
                            .min_size(egui::vec2(button_width, secondary_height))
                            .corner_radius(egui::CornerRadius::same(8))
                            .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 8))
                            .stroke(egui::Stroke::new(1.0, TECH_GRAY))
                        };

                        if ui
                            .add(secondary_button(
                                egui_phosphor::regular::GEAR,
                                self.t("buttons.settings"),
                            ))
                            .clicked()
                        {
                            self.show_settings = true;
                        }

                        if ui
                            .add(secondary_button(
                                egui_phosphor::regular::INFO,
                                self.t("buttons.about"),
                            ))
                            .clicked()
                        {
                            self.show_about = true;
                        }

                        // Add bottom spacing for scrolling
                        ui.allocate_space(egui::vec2(0.0, get_adaptive_font_size(4.0, ctx)));
                    });
            });

        // Render central content panel using the dedicated function
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.global_style())
                    .fill(egui::Color32::from_rgb(12, 18, 26)),
            )
            .show(ui, |ui| {
                // Handle drag and drop
                let dropped = ctx.input(|i| i.raw.dropped_files.clone());
                if !dropped.is_empty() {
                    for df in dropped {
                        if !self.loading {
                            let dropped_path = df.path();
                            let path = if dropped_path.exists() {
                                dropped_path.to_path_buf()
                            } else {
                                // On the web (or for virtual files) read the dropped bytes
                                // and persist them to a temporary file.
                                match df.bytes() {
                                    Ok(bytes) => {
                                        let file_name = dropped_path
                                            .file_name()
                                            .map(std::path::PathBuf::from)
                                            .unwrap_or_else(|| {
                                                std::path::PathBuf::from("dropped.gguf")
                                            });
                                        let tmp = std::env::temp_dir().join(file_name);
                                        match std::fs::write(&tmp, &bytes) {
                                            Ok(_) => tmp,
                                            Err(e) => {
                                                eprintln!(
                                                    "{}",
                                                    self.t_with_args(
                                                        "messages.file_open_error",
                                                        &[&e.to_string()]
                                                    )
                                                );
                                                continue;
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!(
                                            "{}",
                                            self.t_with_args(
                                                "messages.file_open_error",
                                                &[&e.to_string()]
                                            )
                                        );
                                        continue;
                                    }
                                }
                            };
                            self.loading = true;
                            *self.loading_progress.lock().unwrap() = 0.0;
                            *self.loading_result.lock().unwrap() = None;
                            let progress_clone = Arc::clone(&self.loading_progress);
                            let result_clone = Arc::clone(&self.loading_result);
                            crate::gui::loader::load_gguf_metadata_async(
                                path,
                                progress_clone,
                                result_clone,
                            );
                        }
                    }
                }

                // Show progress bar if loading
                if self.loading {
                    ui.add(
                        egui::ProgressBar::new(current_progress)
                            .show_percentage()
                            .fill(egui::Color32::from_rgb(30, 58, 138)),
                    );
                    ui.label(
                        egui::RichText::new(self.t("messages.loading"))
                            .color(TECH_GRAY)
                            .size(get_adaptive_font_size(14.0, ctx)),
                    );
                }

                // Filter section
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{}:", self.t("buttons.filter")))
                            .color(TECH_GRAY)
                            .size(get_adaptive_font_size(14.0, ctx)),
                    );

                    let available_width = ui.available_width();
                    let label_width = get_adaptive_font_size(50.0, ctx);
                    let button_width = get_adaptive_font_size(120.0, ctx);

                    let total_reserved_width = label_width
                        + if !self.filter.is_empty() {
                            button_width
                        } else {
                            0.0
                        };
                    let filter_width = (available_width - total_reserved_width).clamp(100.0, 400.0);

                    ui.add_sized(
                        [filter_width, get_adaptive_font_size(20.0, ctx)],
                        egui::TextEdit::singleline(&mut self.filter),
                    );

                    if !self.filter.is_empty()
                        && ui
                            .add_sized(
                                [button_width, get_adaptive_font_size(20.0, ctx)],
                                egui::Button::new(format!(
                                    "{} {}",
                                    egui_phosphor::regular::X,
                                    self.t("buttons.clear")
                                )),
                            )
                            .clicked()
                    {
                        self.filter.clear();
                    }
                });

                ui.add_space(get_adaptive_font_size(16.0, ctx));

                // Pre-compute translated strings to avoid borrowing issues
                let view_text = self.t("buttons.view");
                let no_metadata_text = self.t("messages.no_metadata");
                let binary_long_text = self.t("data.binary_long");
                let base64_text = self.t("data.base64");

                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        let mut first = true;
                        let filtered_entries: Vec<_> = self
                            .metadata
                            .clone()
                            .into_iter()
                            .filter(|entry| {
                                entry.key.contains(&self.filter)
                                    || entry.display_value.contains(&self.filter)
                            })
                            .collect();

                        for entry in filtered_entries {
                            let k = &entry.key;
                            let v = &entry.display_value;
                            egui::Frame::group(ui.style())
                                .inner_margin(egui::Margin::symmetric(12, 10))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    INSPECTOR_BLUE.linear_multiply(0.55),
                                ))
                                .corner_radius(egui::CornerRadius::same(10))
                                .fill(egui::Color32::from_rgba_unmultiplied(14, 24, 38, 200))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        let key_label = egui::RichText::new(k)
                                            .color(GADGET_YELLOW)
                                            .strong()
                                            .size(get_adaptive_font_size(14.0, ctx));

                                        let key_response = ui.label(key_label.clone());
                                        if let Some(tooltip_key) = match k.as_str() {
                                            "tokenizer.chat_template" => {
                                                Some("tooltips.tokenizer.chat_template")
                                            }
                                            "tokenizer.ggml.tokens" => {
                                                Some("tooltips.tokenizer.ggml_tokens")
                                            }
                                            "tokenizer.ggml.merges" => {
                                                Some("tooltips.tokenizer.ggml_merges")
                                            }
                                            _ => None,
                                        } {
                                            let hint = self.t(tooltip_key);
                                            if !hint.is_empty() && hint != tooltip_key {
                                                key_response.on_hover_text(hint);
                                            }
                                        }

                                        ui.add_space(get_adaptive_font_size(4.0, ctx));
                                        ui.separator();
                                        ui.add_space(get_adaptive_font_size(6.0, ctx));

                                        if k == "tokenizer.chat_template" {
                                            if ui
                                                .button(format!(
                                                    "{} {}",
                                                    egui_phosphor::regular::EYE,
                                                    view_text
                                                ))
                                                .clicked()
                                            {
                                                self.selected_ggml_tokens = None;
                                                self.selected_ggml_merges = None;
                                                self.selected_chat_template =
                                                    entry.full_value.clone();
                                            }
                                        } else if k == "tokenizer.ggml.tokens" {
                                            if ui
                                                .button(format!(
                                                    "{} {}",
                                                    egui_phosphor::regular::EYE,
                                                    view_text
                                                ))
                                                .clicked()
                                            {
                                                self.selected_chat_template = None;
                                                self.selected_ggml_merges = None;
                                                self.selected_ggml_tokens =
                                                    entry.full_value.clone();
                                            }
                                        } else if k == "tokenizer.ggml.merges" {
                                            if ui
                                                .button(format!(
                                                    "{} {}",
                                                    egui_phosphor::regular::EYE,
                                                    view_text
                                                ))
                                                .clicked()
                                            {
                                                self.selected_chat_template = None;
                                                self.selected_ggml_tokens = None;
                                                self.selected_ggml_merges =
                                                    entry.full_value.clone();
                                            }
                                        } else if v.len() > 1024 || v.contains("\0") {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    egui::RichText::new(&binary_long_text)
                                                        .color(egui::Color32::LIGHT_GRAY)
                                                        .size(get_adaptive_font_size(12.0, ctx)),
                                                );
                                                if ui
                                                    .button(format!(
                                                        "{} {} {}",
                                                        egui_phosphor::regular::EYE,
                                                        view_text,
                                                        base64_text
                                                    ))
                                                    .clicked()
                                                    && let Err(e) =
                                                        crate::gui::export::show_base64_dialog(v)
                                                {
                                                    eprintln!("Export failed: {}", e);
                                                }
                                            });
                                        } else {
                                            ui.label(
                                                egui::RichText::new(v)
                                                    .color(egui::Color32::WHITE)
                                                    .size(get_adaptive_font_size(12.0, ctx)),
                                            );
                                        }
                                    });
                                });
                            first = false;
                            ui.add_space(get_adaptive_font_size(8.0, ctx));
                        }
                        if first {
                            ctx.request_repaint_after(std::time::Duration::from_millis(16));

                            let drop_height = get_adaptive_font_size(300.0, ctx).max(260.0);
                            let drop_size = egui::vec2(ui.available_width(), drop_height);
                            let (rect, response) =
                                ui.allocate_exact_size(drop_size, egui::Sense::click());

                            let time = ctx.input(|input| input.time);
                            let pulse = (((time * 1.5).sin() + 1.0) * 0.5) as f32;
                            let base_color = INSPECTOR_BLUE.linear_multiply(0.6 + 0.3 * pulse);
                            let fill_color = egui::Color32::from_rgba_unmultiplied(12, 18, 26, 235);
                            let rounding = egui::CornerRadius::same(14);
                            let stroke = egui::Stroke::new(2.0 + pulse, base_color);

                            {
                                let painter = ui.painter();
                                painter.rect(
                                    rect,
                                    rounding,
                                    fill_color,
                                    stroke,
                                    egui::StrokeKind::Inside,
                                );
                                if response.hovered() {
                                    painter.rect_stroke(
                                        rect.shrink(3.0),
                                        rounding,
                                        egui::Stroke::new(
                                            2.5 + pulse,
                                            GADGET_YELLOW.linear_multiply(1.1),
                                        ),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                            }

                            let drop_button_size = egui::vec2(
                                rect.width().min(260.0),
                                get_adaptive_font_size(34.0, ctx),
                            );
                            let inner_rect = rect.shrink(get_adaptive_font_size(24.0, ctx));

                            let mut open_dialog = false;
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(inner_rect)
                                    .layout(egui::Layout::top_down(egui::Align::Center)),
                                |ui| {
                                    ui.set_clip_rect(inner_rect);
                                    ui.add_space(get_adaptive_font_size(18.0, ctx));
                                    ui.label(
                                        egui::RichText::new(
                                            egui_phosphor::regular::CLOUD_ARROW_UP,
                                        )
                                        .size(get_adaptive_font_size(54.0, ctx))
                                        .color(GADGET_YELLOW),
                                    );
                                    ui.add_space(get_adaptive_font_size(8.0, ctx));
                                    ui.label(
                                        egui::RichText::new(self.t("messages.empty_drop"))
                                            .size(get_adaptive_font_size(19.0, ctx))
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                    );
                                    ui.add_space(get_adaptive_font_size(6.0, ctx));
                                    ui.label(
                                        egui::RichText::new(no_metadata_text.clone())
                                            .size(get_adaptive_font_size(14.0, ctx))
                                            .color(TECH_GRAY),
                                    );
                                    ui.add_space(get_adaptive_font_size(14.0, ctx));
                                    let action_button = egui::Button::new(
                                        egui::RichText::new(format!(
                                            "{} {}",
                                            egui_phosphor::regular::FOLDER_OPEN,
                                            self.t("buttons.load")
                                        ))
                                        .size(get_adaptive_font_size(16.0, ctx))
                                        .strong(),
                                    )
                                    .min_size(drop_button_size)
                                    .corner_radius(egui::CornerRadius::same(10))
                                    .fill(GADGET_YELLOW.linear_multiply(0.28))
                                    .stroke(egui::Stroke::new(1.5, GADGET_YELLOW));

                                    if ui.add(action_button).clicked() {
                                        open_dialog = true;
                                    }
                                },
                            );

                            if (open_dialog || response.clicked())
                                && !self.loading
                                && let Some(path) = rfd::FileDialog::new().pick_file()
                            {
                                self.loading = true;
                                *self.loading_progress.lock().unwrap() = 0.0;
                                *self.loading_result.lock().unwrap() = None;
                                let progress_clone = Arc::clone(&self.loading_progress);
                                let result_clone = Arc::clone(&self.loading_result);
                                crate::gui::loader::load_gguf_metadata_async(
                                    path,
                                    progress_clone,
                                    result_clone,
                                );
                            }
                        }
                    });
            });

        // Render dialog windows - these create their own windows so no ui parameter needed
        // We'll implement these directly here for now since the panel functions expect ui parameter

        // Settings dialog
        if self.show_settings {
            let base_width: f32 = if ctx.content_rect().width() >= 1440.0 {
                500.0
            } else {
                400.0
            };
            let base_height: f32 = if ctx.content_rect().width() >= 1440.0 {
                400.0
            } else {
                300.0
            };
            let window_size = [base_width, base_height];

            egui::Window::new(self.t("settings.title"))
                .resizable(true)
                .collapsible(false)
                .default_size(window_size)
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.add_space(get_adaptive_font_size(8.0, ctx));

                        // Language selection section
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{}:", self.t("settings.language")))
                                    .size(get_adaptive_font_size(14.0, ctx))
                                    .color(GADGET_YELLOW),
                            );
                        });

                        ui.add_space(get_adaptive_font_size(4.0, ctx));

                        // Language dropdown
                        let current_language = self.localization_manager.get_current_language();
                        let current_display_name = current_language.display_name();

                        egui::ComboBox::from_label("")
                            .selected_text(
                                egui::RichText::new(current_display_name)
                                    .size(get_adaptive_font_size(14.0, ctx)),
                            )
                            .show_ui(ui, |ui| {
                                for language in self.localization_manager.get_available_languages()
                                {
                                    let display_name = language.display_name();
                                    let is_selected = language == current_language;

                                    if ui
                                        .selectable_label(
                                            is_selected,
                                            egui::RichText::new(display_name)
                                                .size(get_adaptive_font_size(14.0, ctx)),
                                        )
                                        .clicked()
                                        && language != current_language
                                    {
                                        // Change language immediately
                                        if let Err(e) = self
                                            .localization_manager
                                            .set_language_with_persistence(language)
                                        {
                                            eprintln!("Failed to change language: {}", e);
                                        } else {
                                            // Request repaint to update all UI text immediately
                                            ctx.request_repaint();
                                        }
                                    }
                                }
                            });

                        ui.add_space(get_adaptive_font_size(4.0, ctx));
                        ui.label(
                            egui::RichText::new(self.t("settings.language_description"))
                                .size(get_adaptive_font_size(12.0, ctx))
                                .color(TECH_GRAY),
                        );

                        ui.add_space(get_adaptive_font_size(16.0, ctx));

                        // Close button
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(
                                    egui::RichText::new(self.t("buttons.close"))
                                        .size(get_adaptive_font_size(14.0, ctx)),
                                )
                                .clicked()
                            {
                                self.show_settings = false;
                            }
                        });
                    });
                });
        }

        // About dialog
        if self.show_about {
            let base_width: f32 = if ctx.content_rect().width() >= 1440.0 {
                550.0
            } else {
                450.0
            };
            let base_height: f32 = if ctx.content_rect().width() >= 1440.0 {
                450.0
            } else {
                380.0
            };
            let window_size = [base_width, base_height];

            egui::Window::new(self.t("about.title"))
                .resizable(true)
                .collapsible(false)
                .default_size(window_size)
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.heading(egui::RichText::new(self.t("app.title")).size(get_adaptive_font_size(18.0, ctx)));
                        ui.label(egui::RichText::new(format!("{}: 0.3.1", self.t("app.version"))).size(get_adaptive_font_size(14.0, ctx)));
                        ui.label(egui::RichText::new(self.t("about.description")).size(get_adaptive_font_size(14.0, ctx)));
                        ui.label(egui::RichText::new(self.t("about.built_with")).size(get_adaptive_font_size(14.0, ctx)));
                        ui.add_space(get_adaptive_font_size(8.0, ctx));

                        // License information
                        ui.label(egui::RichText::new(self.t("about.license")).size(get_adaptive_font_size(12.0, ctx)).color(GADGET_YELLOW));
                        ui.label(egui::RichText::new(self.t("info.third_party_components")).size(get_adaptive_font_size(12.0, ctx)));
                        ui.label(egui::RichText::new(self.t("info.open_source_licenses")).size(get_adaptive_font_size(12.0, ctx)));
                        ui.add_space(get_adaptive_font_size(4.0, ctx));
                        ui.label(egui::RichText::new(self.t("actions.run_cargo_license")).size(get_adaptive_font_size(11.0, ctx)).color(TECH_GRAY));
                        ui.add_space(get_adaptive_font_size(8.0, ctx));

                        ui.label(egui::RichText::new(self.t("about.copyright")).size(get_adaptive_font_size(12.0, ctx)));

                        // Update status display
                        if let Some(ref status) = self.update_status {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(status).size(get_adaptive_font_size(12.0, ctx)));
                                if status.contains(self.t("messages.update_available").split(':').next().unwrap_or(""))
                                    && ui.button(egui::RichText::new(self.t("actions.download")).size(get_adaptive_font_size(12.0, ctx))).clicked() {
                                    let _ = opener::open("https://github.com/FerrisMind/inspector-gguf/releases/latest");
                                }
                            });
                        }

                        ui.horizontal(|ui| {
                            // Update check button
                            if ui.button(egui::RichText::new(format!("{} {}", egui_phosphor::regular::ARROW_CLOCKWISE, self.t("about.check_updates"))).size(get_adaptive_font_size(14.0, ctx))).clicked() {
                                self.update_status = Some(self.t("messages.checking_updates"));
                                ctx.request_repaint();

                                match check_for_updates() {
                                    Ok(status) => {
                                        // Translate the status message based on content
                                        if status.starts_with("new_version_available:") {
                                            let version = status.split(':').nth(1).unwrap_or("");
                                            self.update_status = Some(self.t_with_args("messages.update_available", &[version]));
                                        } else if status == "latest_version" {
                                            self.update_status = Some(self.t("messages.up_to_date"));
                                        } else if status == "releases_not_found" {
                                            self.update_status = Some(self.t("errors.releases_not_found"));
                                        } else {
                                            self.update_status = Some(status);
                                        }
                                    }
                                    Err(e) => {
                                        let error_msg = e.to_string();
                                        if error_msg.starts_with("github_api_failed:") {
                                            let status_code = error_msg.split(':').nth(1).unwrap_or("");
                                            self.update_status = Some(self.t_with_args("errors.github_api_failed", &[status_code]));
                                        } else if error_msg == "parse_tag_failed" {
                                            self.update_status = Some(self.t("errors.parse_tag_failed"));
                                        } else {
                                            self.update_status = Some(self.t_with_args("messages.update_error", &[&error_msg]));
                                        }
                                        eprintln!("Update check failed: {}", e);
                                    }
                                }
                            }

                            // GitHub button
                            if ui.button(egui::RichText::new(format!("{} {}", egui_phosphor::regular::GITHUB_LOGO, self.t("about.github"))).size(get_adaptive_font_size(14.0, ctx))).clicked() {
                                let _ = opener::open("https://github.com/FerrisMind/inspector-gguf");
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(egui::RichText::new(self.t("buttons.close")).size(get_adaptive_font_size(14.0, ctx))).clicked() {
                                    self.show_about = false;
                                }
                            });
                        });
                    });
                });
        }
    }
}

impl LanguageProvider for GgufApp {
    fn t(&self, key: &str) -> String {
        self.localization_manager.get_text(key)
    }

    fn t_with_args(&self, key: &str, args: &[&str]) -> String {
        let mut text = self.localization_manager.get_text(key);

        // Simple argument substitution using {0}, {1}, etc.
        for (i, arg) in args.iter().enumerate() {
            let placeholder = format!("{{{}}}", i);
            text = text.replace(&placeholder, arg);
        }

        text
    }
}
