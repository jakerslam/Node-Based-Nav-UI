use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EntryType {
    File,
    Directory,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
    pub entry_type: EntryType,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DirectorySnapshot {
    pub path: String,
    pub entries: Vec<DirectoryEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LayoutNode {
    pub id: u32,
    pub name: String,
    pub path: String,
    pub entry_type: EntryType,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub is_center: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LayoutEdge {
    pub from_id: u32,
    pub to_id: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LayoutModel {
    pub center_id: u32,
    pub nodes: Vec<LayoutNode>,
    pub edges: Vec<LayoutEdge>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LayoutConfig {
    pub min_child_radius: f32,
    pub max_child_radius: f32,
    pub base_ring_padding: f32,
    pub ring_step: f32,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            min_child_radius: 24.0,
            max_child_radius: 48.0,
            base_ring_padding: 16.0,
            ring_step: 10.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    EmptyPath,
    EmptyEntryName(usize),
    EmptyEntryPath(usize),
    DuplicatePath(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    NonPositiveRadius,
    InvalidScaleRatio,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    InvalidSnapshot(SnapshotError),
    InvalidConfig(ConfigError),
}

pub fn validate_snapshot(snapshot: &DirectorySnapshot) -> Result<(), SnapshotError> {
    if snapshot.path.trim().is_empty() {
        return Err(SnapshotError::EmptyPath);
    }

    let mut paths = std::collections::HashSet::new();
    for (index, entry) in snapshot.entries.iter().enumerate() {
        if entry.name.trim().is_empty() {
            return Err(SnapshotError::EmptyEntryName(index));
        }
        if entry.path.trim().is_empty() {
            return Err(SnapshotError::EmptyEntryPath(index));
        }
        if !paths.insert(entry.path.clone()) {
            return Err(SnapshotError::DuplicatePath(entry.path.clone()));
        }
    }

    Ok(())
}

fn validate_config(config: &LayoutConfig) -> Result<(), ConfigError> {
    if config.min_child_radius <= 0.0 || config.max_child_radius <= 0.0 {
        return Err(ConfigError::NonPositiveRadius);
    }

    let expected = config.min_child_radius * 2.0;
    if (config.max_child_radius - expected).abs() > 0.001 {
        return Err(ConfigError::InvalidScaleRatio);
    }

    Ok(())
}

pub fn layout_directory_with_config(
    snapshot: &DirectorySnapshot,
    center_radius: f32,
    config: &LayoutConfig,
) -> Result<LayoutModel, LayoutError> {
    validate_snapshot(snapshot).map_err(LayoutError::InvalidSnapshot)?;
    validate_config(config).map_err(LayoutError::InvalidConfig)?;

    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    let center_id = 0;
    nodes.push(LayoutNode {
        id: center_id,
        name: snapshot.path.clone(),
        path: snapshot.path.clone(),
        entry_type: EntryType::Directory,
        x: 0.0,
        y: 0.0,
        radius: center_radius,
        is_center: true,
    });

    if snapshot.entries.is_empty() {
        return Ok(LayoutModel {
            center_id,
            nodes,
            edges,
        });
    }

    let mut entries = snapshot.entries.clone();
    entries.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.path.cmp(&b.path))
    });

    let (min_size, max_size) = entries.iter().fold((u64::MAX, 0), |acc, e| {
        (acc.0.min(e.size_bytes), acc.1.max(e.size_bytes))
    });

    let n = entries.len() as f32;
    let ring_radius = center_radius
        + config.max_child_radius
        + config.base_ring_padding
        + config.ring_step * n.sqrt();
    let angle_step = (std::f32::consts::TAU) / n;

    for (i, entry) in entries.into_iter().enumerate() {
        let size_norm = if max_size == min_size {
            1.0
        } else {
            (entry.size_bytes.saturating_sub(min_size)) as f32
                / (max_size - min_size) as f32
        };

        let radius = config.min_child_radius
            + size_norm * (config.max_child_radius - config.min_child_radius);
        let angle = angle_step * i as f32;
        let x = ring_radius * angle.cos();
        let y = ring_radius * angle.sin();

        let node_id = (i as u32) + 1;
        nodes.push(LayoutNode {
            id: node_id,
            name: entry.name,
            path: entry.path,
            entry_type: entry.entry_type,
            x,
            y,
            radius,
            is_center: false,
        });

        edges.push(LayoutEdge {
            from_id: center_id,
            to_id: node_id,
        });
    }

    Ok(LayoutModel {
        center_id,
        nodes,
        edges,
    })
}

pub fn layout_directory(
    snapshot: &DirectorySnapshot,
    center_radius: f32,
) -> Result<LayoutModel, LayoutError> {
    layout_directory_with_config(snapshot, center_radius, &LayoutConfig::default())
}
