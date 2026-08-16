use eframe::egui;
use std::collections::HashSet;
use crate::db::Database;
use crate::export::Exporter;
use crate::model::OutlinerTree;

pub struct MyOutlinerApp {
    pub tree: OutlinerTree,
    pub db: Database,
    pub search_query: String,
    pub matching_uuids: HashSet<String>,
    pub notification_msg: Option<(String, std::time::Instant)>,
    pub dragging_node_id: Option<indextree::NodeId>,
}

impl MyOutlinerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let db = Database::open_default().expect("Failed to open SQLite database");
        let tree = db.load_tree().unwrap_or(None).unwrap_or_else(|| {
            let mut t = OutlinerTree::new();
            let root = t.root_id;
            let welcome = t.insert_child(root, "Welcome to MyOutliner!");
            t.insert_child(welcome, "Press Tab to indent, Shift+Tab to outdent");
            t.insert_child(welcome, "Press Enter to create a new item");
            t.insert_child(welcome, "Press Backspace at start to delete or merge");
            t.insert_child(welcome, "Drag bullets or use Alt+Up/Down to reorder items");
            t.insert_child(welcome, "Right-click anywhere to open outline actions (Export / Clear)");
            t
        });

        Self {
            tree,
            db,
            search_query: String::new(),
            matching_uuids: HashSet::new(),
            notification_msg: None,
            dragging_node_id: None,
        }
    }

    pub fn set_notification(&mut self, msg: impl Into<String>) {
        self.notification_msg = Some((msg.into(), std::time::Instant::now()));
    }

    pub fn perform_search(&mut self) {
        if self.search_query.trim().is_empty() {
            self.matching_uuids.clear();
        } else if let Ok(matches) = self.db.search(&self.search_query) {
            self.matching_uuids = matches;
        }
    }
}

impl eframe::App for MyOutlinerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Enforce Light Theme (Dark text on Light background)
        let mut light_visuals = egui::Visuals::light();
        light_visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(250, 250, 248);
        light_visuals.panel_fill = egui::Color32::from_rgb(252, 252, 250);
        ctx.set_visuals(light_visuals);

        // Configure base text sizes
        ctx.style_mut(|style| {
            style.text_styles = [
                (egui::TextStyle::Heading, egui::FontId::new(22.0, egui::FontFamily::Proportional)),
                (egui::TextStyle::Body, egui::FontId::new(16.0, egui::FontFamily::Proportional)),
                (egui::TextStyle::Button, egui::FontId::new(15.0, egui::FontFamily::Proportional)),
                (egui::TextStyle::Small, egui::FontId::new(13.0, egui::FontFamily::Proportional)),
            ].into();
        });

        // Auto-clear toast notification after 3 seconds
        if let Some((_, time)) = &self.notification_msg {
            if time.elapsed().as_secs() > 3 {
                self.notification_msg = None;
            }
        }

        // Bottom status bar (subtle)
        egui::TopBottomPanel::bottom("bottom_status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some((msg, _)) = &self.notification_msg {
                    ui.colored_label(egui::Color32::from_rgb(0, 102, 204), format!("ℹ {}", msg));
                    ui.separator();
                }
                ui.label(
                    egui::RichText::new("Right-click for options | Drag bullets to reorder | Tab/Shift+Tab to indent/outdent | Alt+Up/Down to move")
                        .size(12.0)
                        .color(egui::Color32::GRAY)
                );
            });
        });

        // Central Panel: Distraction-free Document Editor
        let central_response = egui::CentralPanel::default().show(ctx, |ui| {
            super::tree_view::render_tree_view(ui, self);
        }).response;

        // Attach Context Menu to Central Panel response (100% reliable right-click)
        central_response.context_menu(|ui| {
            // Zoom location option if zoomed in
            let breadcrumbs = self.tree.get_breadcrumbs();
            if breadcrumbs.len() > 1 {
                ui.menu_button("Zoom Location", |ui| {
                    for (node_id, title) in breadcrumbs {
                        let label_text = if title.is_empty() { "Untitled".to_string() } else { title };
                        if ui.button(label_text).clicked() {
                            self.tree.zoom_to_root(node_id);
                            ui.close_menu();
                        }
                    }
                });
                ui.separator();
            }

            if ui.button("Export...").clicked() {
                ui.close_menu();

                let zoom = self.tree.current_zoom_root_id();
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Export Outline")
                    .set_file_name("outline.org")
                    .add_filter("Org Mode (.org)", &["org"])
                    .add_filter("Markdown (.md)", &["md", "markdown"])
                    .add_filter("OPML (.opml)", &["opml", "xml"])
                    .add_filter("JSON (.json)", &["json"])
                    .save_file()
                {
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("org")
                        .to_lowercase();

                    let content = match ext.as_str() {
                        "md" | "markdown" => Exporter::to_markdown(&self.tree, zoom),
                        "opml" | "xml" => Exporter::to_opml(&self.tree, zoom),
                        "json" => Exporter::to_json(&self.tree, zoom),
                        _ => Exporter::to_org_mode(&self.tree, zoom),
                    };

                    if let Err(e) = std::fs::write(&path, content) {
                        self.set_notification(format!("Export failed: {}", e));
                    } else {
                        let filename = path.file_name().unwrap_or_default().to_string_lossy();
                        self.set_notification(format!("Exported to {}", filename));
                    }
                }
            }

            if ui.button("Clear").clicked() {
                let dir_name = std::env::current_dir()
                    .ok()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .unwrap_or_else(|| "Root".to_string());

                let mut t = OutlinerTree::new();
                if let Some(root_node) = t.arena.get_mut(t.root_id) {
                    root_node.get_mut().content = dir_name;
                }
                self.tree = t;
                self.db.save_tree(&self.tree).ok();
                self.set_notification("Cleared outline.");
                ui.close_menu();
            }
        });

        // Save tree on edits
        self.db.save_tree(&self.tree).ok();
    }
}
