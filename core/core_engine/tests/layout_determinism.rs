use core_engine::{layout_directory, DirectoryEntry, DirectorySnapshot, EntryType, LayoutConfig};
use pretty_assertions::assert_eq;

fn sample_snapshot() -> DirectorySnapshot {
    DirectorySnapshot {
        path: "/root".to_string(),
        entries: vec![
            DirectoryEntry {
                name: "b.txt".to_string(),
                path: "/root/b.txt".to_string(),
                entry_type: EntryType::File,
                size_bytes: 100,
            },
            DirectoryEntry {
                name: "a".to_string(),
                path: "/root/a".to_string(),
                entry_type: EntryType::Directory,
                size_bytes: 1_000,
            },
            DirectoryEntry {
                name: "c".to_string(),
                path: "/root/c".to_string(),
                entry_type: EntryType::Directory,
                size_bytes: 10,
            },
        ],
    }
}

#[test]
fn layout_is_deterministic() {
    let snapshot = sample_snapshot();
    let model_a = layout_directory(&snapshot, 60.0).expect("layout ok");
    let model_b = layout_directory(&snapshot, 60.0).expect("layout ok");
    assert_eq!(model_a, model_b);
}

#[test]
fn child_radius_scales_between_min_and_max() {
    let snapshot = sample_snapshot();
    let model = layout_directory(&snapshot, 60.0).expect("layout ok");

    let mut child_radii: Vec<f32> = model
        .nodes
        .iter()
        .filter(|n| !n.is_center)
        .map(|n| n.radius)
        .collect();

    child_radii.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let min = child_radii.first().copied().unwrap();
    let max = child_radii.last().copied().unwrap();

    assert!(max >= min);
    assert!(max <= min * 1.23);
}

#[test]
fn config_allows_radius_tuning_with_ratio() {
    let snapshot = sample_snapshot();
    let config = LayoutConfig {
        min_child_radius: 30.0,
        max_child_radius: 36.9,
        base_ring_padding: 20.0,
        ring_step: 12.0,
        min_node_gap: 6.0,
    };

    let model = core_engine::layout_directory_with_config(&snapshot, 60.0, &config)
        .expect("layout ok");

    let mut child_radii: Vec<f32> = model
        .nodes
        .iter()
        .filter(|n| !n.is_center)
        .map(|n| n.radius)
        .collect();

    child_radii.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let min = child_radii.first().copied().unwrap();
    let max = child_radii.last().copied().unwrap();

    assert_eq!(min, 30.0);
    assert_eq!(max, 36.9);
}

#[test]
fn snapshot_validation_rejects_duplicate_paths() {
    let snapshot = DirectorySnapshot {
        path: "/root".to_string(),
        entries: vec![
            DirectoryEntry {
                name: "dup".to_string(),
                path: "/root/dup".to_string(),
                entry_type: EntryType::File,
                size_bytes: 1,
            },
            DirectoryEntry {
                name: "dup2".to_string(),
                path: "/root/dup".to_string(),
                entry_type: EntryType::File,
                size_bytes: 2,
            },
        ],
    };

    let result = layout_directory(&snapshot, 60.0);
    assert!(result.is_err());
}
