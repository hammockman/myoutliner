use eframe::egui;
use indextree::NodeId;
use crate::gui::app::MyOutlinerApp;
use crate::model::FocusTarget;

fn font_for_depth(depth: usize, is_root: bool) -> egui::FontId {
    if is_root {
        egui::FontId::new(24.0, egui::FontFamily::Proportional) // Document Title Header
    } else {
        match depth {
            1 => egui::FontId::new(17.0, egui::FontFamily::Proportional), // Level 1 sub-heading
            2 => egui::FontId::new(15.5, egui::FontFamily::Proportional), // Level 2
            _ => egui::FontId::new(14.0, egui::FontFamily::Proportional), // Level 3+
        }
    }
}

fn color_for_depth(depth: usize, is_root: bool, completed: bool) -> egui::Color32 {
    if completed {
        return egui::Color32::GRAY;
    }
    if is_root {
        egui::Color32::from_rgb(0, 0, 0) // Crisp document title
    } else {
        match depth {
            1 => egui::Color32::from_rgb(20, 20, 25),
            2 => egui::Color32::from_rgb(50, 50, 55),
            _ => egui::Color32::from_rgb(80, 80, 85),
        }
    }
}

fn bullet_size_for_depth(depth: usize) -> f32 {
    match depth {
        1 => 15.0,
        2 => 13.5,
        _ => 12.0,
    }
}

pub fn render_tree_view(ui: &mut egui::Ui, app: &mut MyOutlinerApp) {
    let visible_list = app.tree.get_visible_flat_list();

    let pointer_pos = ui.input(|i| i.pointer.interact_pos());
    let mouse_released = ui.input(|i| i.pointer.any_released());

    // Show floating drag preview window near mouse cursor during active drag
    if let Some(source_id) = app.dragging_node_id {
        if let Some(pos) = pointer_pos {
            if let Some(node) = app.tree.arena.get(source_id) {
                let label = node.get().content.as_str();
                let text = if label.is_empty() { "Moving item..." } else { label };
                egui::Area::new(egui::Id::new("dnd_drag_preview"))
                    .pivot(egui::Align2::LEFT_TOP)
                    .fixed_pos(pos + egui::vec2(12.0, 12.0))
                    .interactable(false)
                    .show(ui.ctx(), |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.label(format!("⋮ {}", text));
                        });
                    });
            }
        }
    }
    
    // Actions to execute after UI loop
    enum Action {
        AddFirstChild(NodeId),
        Split(NodeId, usize),
        Merge(NodeId),
        Indent(NodeId),
        Outdent(NodeId),
        MoveUp(NodeId),
        MoveDown(NodeId),
        MoveAfter(NodeId, NodeId),
        ToggleComplete(NodeId),
        ToggleCollapse(NodeId),
        ZoomIn(NodeId),
        ZoomOut,
        FocusPrev(NodeId),
        FocusNext(NodeId),
        FocusNote(NodeId),
        FocusTitle(NodeId),
    }

    let mut pending_action: Option<Action> = None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(8.0);

        for item in &visible_list {
            let node_id = item.id;
            let depth = item.depth;
            let is_root = item.is_root;

            // If search filter is active, skip non-matching nodes (unless root)
            if !is_root && !app.matching_uuids.is_empty() {
                if let Some(node) = app.tree.arena.get(node_id) {
                    if !app.matching_uuids.contains(&node.get().uuid) {
                        continue;
                    }
                }
            }

            let is_title_focused = app.tree.focus_target == Some(FocusTarget::Title(node_id));
            let is_note_focused = app.tree.focus_target == Some(FocusTarget::Note(node_id));
            let is_selected = is_title_focused || is_note_focused;

            // Soft background tint for selected widget
            let row_bg = if is_selected {
                egui::Color32::from_rgb(240, 243, 248)
            } else {
                egui::Color32::TRANSPARENT
            };

            let mut row_rect = egui::Rect::NOTHING;

            egui::Frame::none()
                .fill(row_bg)
                .rounding(4.0)
                .inner_margin(egui::Margin::symmetric(4.0, 2.0))
                .show(ui, |ui| {
                    let row_response = ui.horizontal(|ui| {
                        if is_root {
                            // Document Header: No indentation, no bullet button
                            ui.add_space(4.0);
                        } else {
                            // Child Item: Indentation spacing
                            let indent_width = ((depth.saturating_sub(1)) as f32) * 24.0;
                            ui.add_space(indent_width);

                            // Bullet Icon
                            let bullet_symbol = if item.completed {
                                "✓"
                            } else if item.collapsed && item.has_children {
                                "▶"
                            } else if item.has_children {
                                "▼"
                            } else {
                                "•"
                            };

                            let bullet_color = if item.completed {
                                egui::Color32::GRAY
                            } else if item.has_children {
                                egui::Color32::from_rgb(0, 102, 204)
                            } else {
                                egui::Color32::DARK_GRAY
                            };

                            let bullet_size = bullet_size_for_depth(depth);

                            // Bullet button supporting BOTH click and drag
                            let bullet_btn = ui.add(
                                egui::Button::new(
                                    egui::RichText::new(bullet_symbol)
                                        .color(bullet_color)
                                        .size(bullet_size)
                                        .strong()
                                )
                                .sense(egui::Sense::click_and_drag())
                                .frame(false)
                            );

                            if bullet_btn.drag_started() {
                                app.dragging_node_id = Some(node_id);
                            }

                            if bullet_btn.clicked() {
                                if ui.input(|i| i.modifiers.ctrl) {
                                    pending_action = Some(Action::ZoomIn(node_id));
                                } else if item.has_children {
                                    pending_action = Some(Action::ToggleCollapse(node_id));
                                }
                            }

                            if bullet_btn.secondary_clicked() {
                                pending_action = Some(Action::ToggleComplete(node_id));
                            }

                            bullet_btn.on_hover_text(
                                "Drag bullet to reorder\nClick to expand/collapse\nCtrl-click to Zoom In\nRight-click to toggle Complete"
                            );
                        }

                        // Node Content Title Field
                        let mut content = item.content.clone();
                        if let Some(node_data) = app.tree.arena.get_mut(node_id) {
                            content = node_data.get().content.clone();
                        }

                        let text_font = font_for_depth(depth, is_root);
                        let text_color = color_for_depth(depth, is_root, item.completed);
                        let hint_text = if is_root { "Untitled Document" } else { "" };

                        let text_edit = egui::TextEdit::singleline(&mut content)
                            .hint_text(hint_text)
                            .font(text_font)
                            .text_color(text_color)
                            .desired_width(f32::INFINITY)
                            .lock_focus(true)
                            .frame(false);

                        let output = text_edit.show(ui);
                        let response = output.response;

                        // Request focus if programmatically targeted
                        if is_title_focused && !response.has_focus() {
                            response.request_focus();
                        }

                        // Update node content when modified
                        if response.changed() {
                            if let Some(node_data) = app.tree.arena.get_mut(node_id) {
                                node_data.get_mut().content = content.clone();
                                node_data.get_mut().updated_at = chrono::Utc::now().timestamp();
                            }
                        }

                        if response.gained_focus() {
                            app.tree.focus_target = Some(FocusTarget::Title(node_id));
                        }

                        // Handle Keyboard events for focused Title field
                        if response.has_focus() {
                            let caret_index = output.cursor_range
                                .map(|r| r.primary.ccursor.index)
                                .unwrap_or(content.len());

                            let ctx = ui.ctx();
                            ctx.input_mut(|i| {
                                let ctrl = i.modifiers.ctrl;
                                let alt = i.modifiers.alt;
                                let _shift = i.modifiers.shift;

                                if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter) {
                                    pending_action = Some(Action::FocusNote(node_id));
                                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                                    if is_root {
                                        pending_action = Some(Action::AddFirstChild(node_id));
                                    } else {
                                        pending_action = Some(Action::Split(node_id, caret_index));
                                    }
                                } else if !is_root && i.consume_key(egui::Modifiers::CTRL, egui::Key::Enter) {
                                    pending_action = Some(Action::ToggleComplete(node_id));
                                } else if !is_root && i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab) {
                                    pending_action = Some(Action::Outdent(node_id));
                                } else if !is_root && i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                                    pending_action = Some(Action::Indent(node_id));
                                } else if !is_root && (alt || ctrl) && i.key_pressed(egui::Key::ArrowUp) {
                                    i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp);
                                    i.consume_key(egui::Modifiers::CTRL, egui::Key::ArrowUp);
                                    pending_action = Some(Action::MoveUp(node_id));
                                } else if !is_root && (alt || ctrl) && i.key_pressed(egui::Key::ArrowDown) {
                                    i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown);
                                    i.consume_key(egui::Modifiers::CTRL, egui::Key::ArrowDown);
                                    pending_action = Some(Action::MoveDown(node_id));
                                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                                    pending_action = Some(Action::FocusPrev(node_id));
                                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                                    pending_action = Some(Action::FocusNext(node_id));
                                } else if !is_root && i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace) {
                                    if caret_index == 0 {
                                        pending_action = Some(Action::Merge(node_id));
                                    }
                                } else if ctrl && i.consume_key(egui::Modifiers::CTRL, egui::Key::CloseBracket) {
                                    pending_action = Some(Action::ZoomIn(node_id));
                                } else if ctrl && i.consume_key(egui::Modifiers::CTRL, egui::Key::OpenBracket) {
                                    pending_action = Some(Action::ZoomOut);
                                }
                            });
                        }
                    }).response;

                    row_rect = row_response.rect;

                    // Note Section
                    let has_note = !item.note.is_empty();

                    if has_note || is_note_focused {
                        ui.horizontal(|ui| {
                            let indent_width = if is_root { 8.0 } else { (depth as f32) * 24.0 + 8.0 };
                            ui.add_space(indent_width);

                            let mut note_content = item.note.clone();

                            let note_edit = egui::TextEdit::multiline(&mut note_content)
                                .hint_text("Shift+Enter to add note / large text block...")
                                .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                                .text_color(egui::Color32::DARK_GRAY)
                                .desired_rows(1)
                                .desired_width(f32::INFINITY)
                                .frame(false);

                            let note_output = note_edit.show(ui);
                            let note_response = note_output.response;

                            if is_note_focused && !note_response.has_focus() {
                                note_response.request_focus();
                            }

                            if note_response.changed() {
                                if let Some(node_data) = app.tree.arena.get_mut(node_id) {
                                    node_data.get_mut().note = note_content;
                                    node_data.get_mut().updated_at = chrono::Utc::now().timestamp();
                                }
                            }

                            if note_response.gained_focus() {
                                app.tree.focus_target = Some(FocusTarget::Note(node_id));
                            }

                            // Return to title on Shift+Enter or Escape inside note field
                            if note_response.has_focus() {
                                ui.ctx().input_mut(|i| {
                                    if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter)
                                        || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                                    {
                                        pending_action = Some(Action::FocusTitle(node_id));
                                    }
                                });
                            }
                        });
                    }
                });

            // Drag-and-Drop Drop Target: Direct cursor coordinate check
            if !is_root {
                if let Some(source_id) = app.dragging_node_id {
                    if source_id != node_id {
                        if let Some(pos) = pointer_pos {
                            if row_rect.contains(pos) {
                                // Draw high-visibility drop line under target row
                                ui.painter().line_segment(
                                    [row_rect.left_bottom(), row_rect.right_bottom()],
                                    egui::Stroke::new(3.0, egui::Color32::from_rgb(0, 102, 204)),
                                );

                                if mouse_released {
                                    pending_action = Some(Action::MoveAfter(source_id, node_id));
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    // Clear active drag payload when mouse button is released
    if mouse_released {
        app.dragging_node_id = None;
    }

    // Execute pending outliner actions
    if let Some(action) = pending_action {
        match action {
            Action::AddFirstChild(node_id) => {
                app.tree.insert_child(node_id, "");
            }
            Action::Split(node_id, caret) => {
                app.tree.split_node(node_id, caret);
            }
            Action::Merge(node_id) => {
                app.tree.merge_with_previous(node_id);
            }
            Action::Indent(node_id) => {
                app.tree.indent_node(node_id);
                app.tree.focus_target = Some(FocusTarget::Title(node_id));
            }
            Action::Outdent(node_id) => {
                app.tree.outdent_node(node_id);
                app.tree.focus_target = Some(FocusTarget::Title(node_id));
            }
            Action::MoveUp(node_id) => {
                app.tree.move_up(node_id);
                app.tree.focus_target = Some(FocusTarget::Title(node_id));
            }
            Action::MoveDown(node_id) => {
                app.tree.move_down(node_id);
                app.tree.focus_target = Some(FocusTarget::Title(node_id));
            }
            Action::MoveAfter(source_id, target_id) => {
                app.tree.move_after(source_id, target_id);
                app.tree.focus_target = Some(FocusTarget::Title(source_id));
                app.dragging_node_id = None;
            }
            Action::ToggleComplete(node_id) => {
                app.tree.toggle_completed(node_id);
            }
            Action::ToggleCollapse(node_id) => {
                app.tree.toggle_collapsed(node_id);
            }
            Action::ZoomIn(node_id) => {
                app.tree.zoom_in(node_id);
            }
            Action::ZoomOut => {
                app.tree.zoom_out();
            }
            Action::FocusPrev(node_id) => {
                if let Some(prev) = app.tree.get_previous_visible_node(node_id) {
                    app.tree.focus_target = Some(FocusTarget::Title(prev));
                }
            }
            Action::FocusNext(node_id) => {
                if let Some(next) = app.tree.get_next_visible_node(node_id) {
                    app.tree.focus_target = Some(FocusTarget::Title(next));
                }
            }
            Action::FocusNote(node_id) => {
                app.tree.focus_target = Some(FocusTarget::Note(node_id));
            }
            Action::FocusTitle(node_id) => {
                app.tree.focus_target = Some(FocusTarget::Title(node_id));
            }
        }
    }
}
