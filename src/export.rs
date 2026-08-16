use indextree::NodeId;
use crate::model::OutlinerTree;

pub struct Exporter;

impl Exporter {
    /// Export outline to Indented Markdown format.
    pub fn to_markdown(tree: &OutlinerTree, start_node: NodeId) -> String {
        let mut out = String::new();
        Self::export_markdown_node(tree, start_node, 0, &mut out);
        out
    }

    fn export_markdown_node(tree: &OutlinerTree, node_id: NodeId, depth: usize, out: &mut String) {
        if node_id != tree.root_id {
            let indent = "  ".repeat(depth.saturating_sub(1));
            if let Some(node) = tree.arena.get(node_id) {
                let data = node.get();
                let check = if data.completed { "[x] " } else { "" };
                out.push_str(&format!("{}- {}{}\n", indent, check, data.content));
                if !data.note.is_empty() {
                    out.push_str(&format!("{}  {}\n", indent, data.note));
                }
            }
        }

        for child in node_id.children(&tree.arena) {
            let next_depth = if node_id == tree.root_id { 1 } else { depth + 1 };
            Self::export_markdown_node(tree, child, next_depth, out);
        }
    }

    /// Export outline to Org Mode format (* Heading, ** Subheading, TODO / DONE).
    pub fn to_org_mode(tree: &OutlinerTree, start_node: NodeId) -> String {
        let mut out = String::new();
        Self::export_org_node(tree, start_node, 1, &mut out);
        out
    }

    fn export_org_node(tree: &OutlinerTree, node_id: NodeId, depth: usize, out: &mut String) {
        if node_id != tree.root_id {
            let stars = "*".repeat(depth);
            if let Some(node) = tree.arena.get(node_id) {
                let data = node.get();
                let todo_kw = if data.completed { "DONE " } else { "" };
                out.push_str(&format!("{} {}{}\n", stars, todo_kw, data.content));
                if !data.note.is_empty() {
                    out.push_str(&format!("  {}\n", data.note));
                }
            }
        }

        for child in node_id.children(&tree.arena) {
            let next_depth = if node_id == tree.root_id { 1 } else { depth + 1 };
            Self::export_org_node(tree, child, next_depth, out);
        }
    }

    /// Export outline to OPML XML format.
    pub fn to_opml(tree: &OutlinerTree, start_node: NodeId) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head>\n    <title>MyOutliner Export</title>\n  </head>\n  <body>\n");
        Self::export_opml_node(tree, start_node, 2, &mut out);
        out.push_str("  </body>\n</opml>\n");
        out
    }

    fn export_opml_node(tree: &OutlinerTree, node_id: NodeId, indent_level: usize, out: &mut String) {
        let indent = " ".repeat(indent_level);

        if node_id != tree.root_id {
            if let Some(node) = tree.arena.get(node_id) {
                let data = node.get();
                let escaped_text = quick_xml::escape::escape(&data.content);
                let escaped_note = quick_xml::escape::escape(&data.note);

                let has_children = node_id.children(&tree.arena).next().is_some();
                if has_children {
                    out.push_str(&format!("{}<outline text=\"{}\" _note=\"{}\">\n", indent, escaped_text, escaped_note));
                } else {
                    out.push_str(&format!("{}<outline text=\"{}\" _note=\"{}\"/>\n", indent, escaped_text, escaped_note));
                }
            }
        }

        let children: Vec<NodeId> = node_id.children(&tree.arena).collect();
        for child in &children {
            let next_indent = if node_id == tree.root_id { 4 } else { indent_level + 2 };
            Self::export_opml_node(tree, *child, next_indent, out);
        }

        if node_id != tree.root_id && !children.is_empty() {
            out.push_str(&format!("{}</outline>\n", indent));
        }
    }

    /// Export outline to JSON format.
    pub fn to_json(tree: &OutlinerTree, start_node: NodeId) -> String {
        let mut nodes = Vec::new();
        for node_id in start_node.descendants(&tree.arena) {
            if let Some(node) = tree.arena.get(node_id) {
                nodes.push(node.get().clone());
            }
        }
        serde_json::to_string_pretty(&nodes).unwrap_or_else(|_| "[]".to_string())
    }
}
