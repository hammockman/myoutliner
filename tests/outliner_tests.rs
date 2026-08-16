use myoutliner::export::Exporter;
use myoutliner::model::OutlinerTree;

#[test]
fn test_tree_creation_and_insertion() {
    let mut tree = OutlinerTree::new();
    let root = tree.root_id;

    let child1 = tree.insert_child(root, "Task 1");
    let _child2 = tree.insert_child(root, "Task 2");

    assert_eq!(tree.get_visible_flat_list().len(), 3);

    let _sub1 = tree.insert_child(child1, "Subtask 1.1");
    assert_eq!(tree.get_visible_flat_list().len(), 4);
}

#[test]
fn test_move_up_down_and_drag_drop() {
    let mut tree = OutlinerTree::new();
    let root = tree.root_id;

    let item1 = tree.insert_child(root, "Item 1");
    let item2 = tree.insert_child(root, "Item 2");
    let item3 = tree.insert_child(root, "Item 3");

    // Move item2 up (should swap with item1)
    let moved_up = tree.move_up(item2);
    assert!(moved_up);

    let flat = tree.get_visible_flat_list();
    assert_eq!(flat[1].id, item2);
    assert_eq!(flat[2].id, item1);

    // Move item2 down (should swap back with item1)
    let moved_down = tree.move_down(item2);
    assert!(moved_down);

    let flat2 = tree.get_visible_flat_list();
    assert_eq!(flat2[1].id, item1);
    assert_eq!(flat2[2].id, item2);

    // Drag and drop: Move item1 to be placed after item3
    let reordered = tree.move_after(item1, item3);
    assert!(reordered);

    let flat3 = tree.get_visible_flat_list();
    assert_eq!(flat3[1].id, item2);
    assert_eq!(flat3[2].id, item3);
    assert_eq!(flat3[3].id, item1);
}

#[test]
fn test_indent_outdent() {
    let mut tree = OutlinerTree::new();
    let root = tree.root_id;

    let item1 = tree.insert_child(root, "Item 1");
    let item2 = tree.insert_child(root, "Item 2");

    let ok = tree.indent_node(item2);
    assert!(ok);

    let flat = tree.get_visible_flat_list();
    assert_eq!(flat[1].id, item1);
    assert_eq!(flat[1].depth, 1);
    assert_eq!(flat[2].id, item2);
    assert_eq!(flat[2].depth, 2);

    let ok_outdent = tree.outdent_node(item2);
    assert!(ok_outdent);

    let flat_after = tree.get_visible_flat_list();
    assert_eq!(flat_after[2].depth, 1);
}

#[test]
fn test_split_and_merge() {
    let mut tree = OutlinerTree::new();
    let root = tree.root_id;

    let item = tree.insert_child(root, "HelloWorld");
    
    let new_item = tree.split_node(item, 5).unwrap();

    let node1_content = tree.arena.get(item).unwrap().get().content.clone();
    let node2_content = tree.arena.get(new_item).unwrap().get().content.clone();

    assert_eq!(node1_content, "Hello");
    assert_eq!(node2_content, "World");

    let merged = tree.merge_with_previous(new_item).unwrap();
    assert_eq!(merged, item);
    let final_content = tree.arena.get(item).unwrap().get().content.clone();
    assert_eq!(final_content, "HelloWorld");
}

#[test]
fn test_org_mode_export() {
    let mut tree = OutlinerTree::new();
    let root = tree.root_id;

    let project = tree.insert_child(root, "My Project");
    let task1 = tree.insert_child(project, "First Task");
    tree.toggle_completed(task1);

    let org = Exporter::to_org_mode(&tree, root);
    assert!(org.contains("* My Project"));
    assert!(org.contains("** DONE First Task"));
}

#[test]
fn test_markdown_export() {
    let mut tree = OutlinerTree::new();
    let root = tree.root_id;

    let project = tree.insert_child(root, "Work");
    let _task = tree.insert_child(project, "Task A");

    let md = Exporter::to_markdown(&tree, root);
    assert!(md.contains("- Work"));
    assert!(md.contains("  - Task A"));
}

#[test]
fn test_app_icon_generation() {
    let icon = myoutliner::gui::icon::create_app_icon();
    assert_eq!(icon.width, 128);
    assert_eq!(icon.height, 128);
    assert!(std::path::Path::new("assets/icon.png").exists());
}

#[test]
fn test_clear_root_node_initialization() {
    let dir_name = std::env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "Root".to_string());

    let mut tree = OutlinerTree::new();
    if let Some(root_node) = tree.arena.get_mut(tree.root_id) {
        root_node.get_mut().content = dir_name.clone();
    }

    let flat = tree.get_visible_flat_list();
    assert_eq!(flat.len(), 1);
    assert_eq!(flat[0].content, dir_name);
}
