use rusqlite::{params, Connection, Result};
use std::collections::HashSet;
use std::path::PathBuf;

use indextree::Arena;
use crate::model::{NodeData, OutlinerTree};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open_default() -> Result<Self> {
        let db_path = PathBuf::from("outline.db");
        Self::open(&db_path)
    }

    pub fn open(path: &PathBuf) -> Result<Self> {
        let conn = Connection::open(path)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS nodes (
                uuid TEXT PRIMARY KEY,
                parent_uuid TEXT,
                prev_sibling_uuid TEXT,
                next_sibling_uuid TEXT,
                content TEXT NOT NULL,
                note TEXT NOT NULL DEFAULT '',
                completed INTEGER NOT NULL DEFAULT 0,
                collapsed INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );",
            [],
        )?;

        // Initialize FTS5 table
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(
                uuid UNINDEXED,
                content,
                note
            );",
            [],
        )?;

        Ok(Self { conn })
    }

    /// Full save of the in-memory tree to SQLite database.
    pub fn save_tree(&mut self, tree: &OutlinerTree) -> Result<()> {
        let tx = self.conn.transaction()?;

        // Clear existing tables
        tx.execute("DELETE FROM nodes;", [])?;
        tx.execute("DELETE FROM nodes_fts;", [])?;

        let mut stmt = tx.prepare(
            "INSERT INTO nodes (
                uuid, parent_uuid, prev_sibling_uuid, next_sibling_uuid,
                content, note, completed, collapsed, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10);",
        )?;

        let mut fts_stmt = tx.prepare(
            "INSERT INTO nodes_fts (uuid, content, note) VALUES (?1, ?2, ?3);",
        )?;

        for node_id in tree.root_id.descendants(&tree.arena) {
            let node = match tree.arena.get(node_id) {
                Some(n) => n,
                None => continue,
            };

            let data = node.get();
            let parent_uuid = node.parent().and_then(|p| tree.arena.get(p)).map(|p| p.get().uuid.clone());
            let prev_uuid = node.previous_sibling().and_then(|p| tree.arena.get(p)).map(|p| p.get().uuid.clone());
            let next_uuid = node.next_sibling().and_then(|p| tree.arena.get(p)).map(|p| p.get().uuid.clone());

            stmt.execute(params![
                data.uuid,
                parent_uuid,
                prev_uuid,
                next_uuid,
                data.content,
                data.note,
                data.completed as i32,
                data.collapsed as i32,
                data.created_at,
                data.updated_at,
            ])?;

            fts_stmt.execute(params![
                data.uuid,
                data.content,
                data.note
            ])?;
        }

        drop(stmt);
        drop(fts_stmt);
        tx.commit()?;

        Ok(())
    }

    /// Load tree from SQLite database if existing rows exist.
    pub fn load_tree(&self) -> Result<Option<OutlinerTree>> {
        let mut stmt = self.conn.prepare(
            "SELECT uuid, parent_uuid, prev_sibling_uuid, next_sibling_uuid, content, note, completed, collapsed, created_at, updated_at FROM nodes;"
        )?;

        struct DbNode {
            uuid: String,
            parent_uuid: Option<String>,
            content: String,
            note: String,
            completed: bool,
            collapsed: bool,
            created_at: i64,
            updated_at: i64,
        }

        let db_nodes: Vec<DbNode> = stmt.query_map([], |row| {
            Ok(DbNode {
                uuid: row.get(0)?,
                parent_uuid: row.get(1)?,
                content: row.get(4)?,
                note: row.get(5)?,
                completed: row.get::<_, i32>(6)? != 0,
                collapsed: row.get::<_, i32>(7)? != 0,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?.collect::<Result<_, _>>()?;

        if db_nodes.is_empty() {
            return Ok(None);
        }

        let mut arena = Arena::new();
        let mut uuid_to_id = std::collections::HashMap::new();

        // 1. Create all nodes in arena
        for db_node in &db_nodes {
            let node_data = NodeData {
                uuid: db_node.uuid.clone(),
                content: db_node.content.clone(),
                note: db_node.note.clone(),
                completed: db_node.completed,
                collapsed: db_node.collapsed,
                created_at: db_node.created_at,
                updated_at: db_node.updated_at,
            };
            let node_id = arena.new_node(node_data);
            uuid_to_id.insert(db_node.uuid.clone(), node_id);
        }

        // 2. Link parents and children
        let mut root_id = None;
        for db_node in &db_nodes {
            let child_id = uuid_to_id[&db_node.uuid];
            if let Some(ref parent_uuid) = db_node.parent_uuid {
                if let Some(&parent_id) = uuid_to_id.get(parent_uuid) {
                    parent_id.append(child_id, &mut arena);
                }
            } else {
                root_id = Some(child_id);
            }
        }

        let root_id = match root_id {
            Some(r) => r,
            None => return Ok(None),
        };

        Ok(Some(OutlinerTree {
            arena,
            root_id,
            zoom_stack: vec![root_id],
            focus_target: None,
            caret_position: 0,
        }))
    }

    /// Perform full-text search across nodes.
    pub fn search(&self, query: &str) -> Result<HashSet<String>> {
        if query.trim().is_empty() {
            return Ok(HashSet::new());
        }

        let fts_query = format!("{}*", query.replace('"', "\"\""));
        let mut stmt = self.conn.prepare("SELECT uuid FROM nodes_fts WHERE nodes_fts MATCH ?1;")?;
        
        let uuids = stmt.query_map([fts_query], |row| row.get::<_, String>(0))?
            .collect::<Result<HashSet<String>, _>>()?;

        Ok(uuids)
    }
}
