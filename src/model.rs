use indextree::{Arena, NodeId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeData {
    pub uuid: String,
    pub content: String,
    pub note: String,
    pub completed: bool,
    pub collapsed: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl NodeData {
    pub fn new(content: impl Into<String>) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            uuid: Uuid::new_v4().to_string(),
            content: content.into(),
            note: String::new(),
            completed: false,
            collapsed: false,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusTarget {
    Title(NodeId),
    Note(NodeId),
}

pub struct OutlinerTree {
    pub arena: Arena<NodeData>,
    pub root_id: NodeId,
    pub zoom_stack: Vec<NodeId>,
    pub focus_target: Option<FocusTarget>,
    pub caret_position: usize,
}

impl OutlinerTree {
    pub fn new() -> Self {
        let mut arena = Arena::new();
        let root_data = NodeData::new("Home");
        let root_id = arena.new_node(root_data);

        Self {
            arena,
            root_id,
            zoom_stack: vec![root_id],
            focus_target: None,
            caret_position: 0,
        }
    }

    pub fn current_zoom_root_id(&self) -> NodeId {
        *self.zoom_stack.last().unwrap_or(&self.root_id)
    }

    pub fn get_breadcrumbs(&self) -> Vec<(NodeId, String)> {
        let mut path = Vec::new();
        let mut curr = Some(self.current_zoom_root_id());
        while let Some(id) = curr {
            if let Some(node) = self.arena.get(id) {
                path.push((id, node.get().content.clone()));
                curr = node.parent();
            } else {
                break;
            }
        }
        path.reverse();
        path
    }

    /// Flatten the visible tree under the current zoom root into a linear sequence of (NodeId, depth).
    /// The current zoom root is included as the first item (is_root: true) to serve as a Document Title.
    pub fn get_visible_flat_list(&self) -> Vec<FlatNodeInfo> {
        let mut result = Vec::new();
        let zoom_root = self.current_zoom_root_id();

        // 1. Add current zoom root as Document Header (is_root: true)
        if let Some(node) = self.arena.get(zoom_root) {
            let data = node.get();
            let has_children = zoom_root.children(&self.arena).next().is_some();
            result.push(FlatNodeInfo {
                id: zoom_root,
                depth: 0,
                is_root: true,
                content: data.content.clone(),
                note: data.note.clone(),
                completed: data.completed,
                collapsed: data.collapsed,
                has_children,
            });
        }

        // 2. Add visible children starting at depth 1
        self.collect_visible_children(zoom_root, 1, &mut result);
        result
    }

    fn collect_visible_children(
        &self,
        parent_id: NodeId,
        depth: usize,
        result: &mut Vec<FlatNodeInfo>,
    ) {
        let children: Vec<NodeId> = parent_id.children(&self.arena).collect();
        for child_id in children {
            let node = match self.arena.get(child_id) {
                Some(n) => n,
                None => continue,
            };

            let data = node.get();
            let has_children = child_id.children(&self.arena).next().is_some();

            result.push(FlatNodeInfo {
                id: child_id,
                depth,
                is_root: false,
                content: data.content.clone(),
                note: data.note.clone(),
                completed: data.completed,
                collapsed: data.collapsed,
                has_children,
            });

            // Only recurse if the node is not collapsed
            if !data.collapsed && has_children {
                self.collect_visible_children(child_id, depth + 1, result);
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct FlatNodeInfo {
    pub id: NodeId,
    pub depth: usize,
    pub is_root: bool,
    pub content: String,
    pub note: String,
    pub completed: bool,
    pub collapsed: bool,
    pub has_children: bool,
}
