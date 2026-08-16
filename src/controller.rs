use indextree::NodeId;
use crate::model::{NodeData, OutlinerTree};

impl OutlinerTree {
    /// Inserts a new sibling immediately after target_id.
    /// Returns the NodeId of the new node.
    pub fn insert_sibling_after(&mut self, target_id: NodeId, content: &str) -> NodeId {
        let _parent_id = match self.arena.get(target_id).and_then(|n| n.parent()) {
            Some(p) => p,
            None => self.current_zoom_root_id(),
        };

        let new_node = self.arena.new_node(NodeData::new(content));
        target_id.insert_after(new_node, &mut self.arena);
        self.focus_target = Some(crate::model::FocusTarget::Title(new_node));
        self.caret_position = 0;
        new_node
    }

    /// Inserts a new child under parent_id.
    pub fn insert_child(&mut self, parent_id: NodeId, content: &str) -> NodeId {
        let new_node = self.arena.new_node(NodeData::new(content));
        parent_id.append(new_node, &mut self.arena);
        self.focus_target = Some(crate::model::FocusTarget::Title(new_node));
        self.caret_position = 0;
        new_node
    }

    /// Split target node content at byte index `caret_pos`.
    /// Left string remains in target_id; Right string goes to a new sibling inserted after target_id.
    pub fn split_node(&mut self, target_id: NodeId, caret_pos: usize) -> Option<NodeId> {
        let node_data = self.arena.get_mut(target_id)?;
        let content = &mut node_data.get_mut().content;

        // Clamp caret_pos to valid character boundary
        let pos = caret_pos.min(content.len());
        let pos = (0..=pos)
            .rev()
            .find(|&p| content.is_char_boundary(p))
            .unwrap_or(0);

        let right_part = content.split_off(pos);
        node_data.get_mut().updated_at = chrono::Utc::now().timestamp();

        let new_node = self.arena.new_node(NodeData::new(right_part));
        target_id.insert_after(new_node, &mut self.arena);

        self.focus_target = Some(crate::model::FocusTarget::Title(new_node));
        self.caret_position = 0;
        Some(new_node)
    }

    /// Indent: move target_id to be the last child of its previous sibling.
    pub fn indent_node(&mut self, target_id: NodeId) -> bool {
        let prev_sibling = match self.arena.get(target_id).and_then(|n| n.previous_sibling()) {
            Some(prev) => prev,
            None => return false,
        };

        // If target_id has a previous sibling, append target_id to prev_sibling
        prev_sibling.append(target_id, &mut self.arena);

        // Ensure prev_sibling is uncollapsed so the user sees their indented node
        if let Some(prev_data) = self.arena.get_mut(prev_sibling) {
            prev_data.get_mut().collapsed = false;
        }

        true
    }

    /// Outdent: move target_id to be a sibling of its parent (inserted directly after parent).
    pub fn outdent_node(&mut self, target_id: NodeId) -> bool {
        let parent_id = match self.arena.get(target_id).and_then(|n| n.parent()) {
            Some(p) => p,
            None => return false,
        };

        // Do not outdent past the top root
        if parent_id == self.root_id {
            return false;
        }

        parent_id.insert_after(target_id, &mut self.arena);
        true
    }

    /// Merge target_id into its preceding node (or delete if empty).
    pub fn merge_with_previous(&mut self, target_id: NodeId) -> Option<NodeId> {
        let prev_node_id = self.get_previous_visible_node(target_id)?;

        let target_content = self.arena.get(target_id)?.get().content.clone();
        
        if let Some(prev_data) = self.arena.get_mut(prev_node_id) {
            let prev_len = prev_data.get().content.len();
            prev_data.get_mut().content.push_str(&target_content);
            prev_data.get_mut().updated_at = chrono::Utc::now().timestamp();
            
            self.caret_position = prev_len;
        }

        // Move children of target_id under prev_node_id before deleting
        let children: Vec<NodeId> = target_id.children(&self.arena).collect();
        for child in children {
            prev_node_id.append(child, &mut self.arena);
        }

        // Remove target_id from arena
        target_id.detach(&mut self.arena);
        target_id.remove_subtree(&mut self.arena);

        self.focus_target = Some(crate::model::FocusTarget::Title(prev_node_id));
        Some(prev_node_id)
    }

    /// Find previous node in visual tree order.
    pub fn get_previous_visible_node(&self, target_id: NodeId) -> Option<NodeId> {
        let flat = self.get_visible_flat_list();
        let idx = flat.iter().position(|f| f.id == target_id)?;
        if idx > 0 {
            Some(flat[idx - 1].id)
        } else {
            None
        }
    }

    /// Find next node in visual tree order.
    pub fn get_next_visible_node(&self, target_id: NodeId) -> Option<NodeId> {
        let flat = self.get_visible_flat_list();
        let idx = flat.iter().position(|f| f.id == target_id)?;
        if idx + 1 < flat.len() {
            Some(flat[idx + 1].id)
        } else {
            None
        }
    }

    pub fn move_up(&mut self, target_id: NodeId) -> bool {
        if target_id == self.root_id {
            return false;
        }
        if let Some(prev) = self.arena.get(target_id).and_then(|n| n.previous_sibling()) {
            target_id.detach(&mut self.arena);
            prev.insert_before(target_id, &mut self.arena);
            true
        } else {
            false
        }
    }

    pub fn move_down(&mut self, target_id: NodeId) -> bool {
        if target_id == self.root_id {
            return false;
        }
        if let Some(next) = self.arena.get(target_id).and_then(|n| n.next_sibling()) {
            target_id.detach(&mut self.arena);
            next.insert_after(target_id, &mut self.arena);
            true
        } else {
            false
        }
    }

    /// Move source_id to be inserted directly after target_id (for drag and drop).
    pub fn move_after(&mut self, source_id: NodeId, target_id: NodeId) -> bool {
        if source_id == target_id || source_id == self.root_id {
            return false;
        }
        // Prevent cycle (do not move a parent into its own descendant)
        if target_id.ancestors(&self.arena).any(|a| a == source_id) {
            return false;
        }
        source_id.detach(&mut self.arena);
        target_id.insert_after(source_id, &mut self.arena);
        true
    }

    pub fn toggle_completed(&mut self, target_id: NodeId) {
        if let Some(data) = self.arena.get_mut(target_id) {
            let val = data.get().completed;
            data.get_mut().completed = !val;
            data.get_mut().updated_at = chrono::Utc::now().timestamp();
        }
    }

    pub fn toggle_collapsed(&mut self, target_id: NodeId) {
        if let Some(data) = self.arena.get_mut(target_id) {
            let val = data.get().collapsed;
            data.get_mut().collapsed = !val;
            data.get_mut().updated_at = chrono::Utc::now().timestamp();
        }
    }

    pub fn zoom_in(&mut self, target_id: NodeId) {
        if target_id != self.current_zoom_root_id() {
            self.zoom_stack.push(target_id);
        }
    }

    pub fn zoom_out(&mut self) -> bool {
        if self.zoom_stack.len() > 1 {
            self.zoom_stack.pop();
            true
        } else {
            false
        }
    }

    pub fn zoom_to_root(&mut self, root_id: NodeId) {
        if let Some(idx) = self.zoom_stack.iter().position(|&id| id == root_id) {
            self.zoom_stack.truncate(idx + 1);
        } else {
            self.zoom_stack = vec![self.root_id, root_id];
        }
    }
}
