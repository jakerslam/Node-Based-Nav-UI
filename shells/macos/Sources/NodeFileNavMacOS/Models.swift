import Foundation

enum EntryType: String, Codable {
    case File
    case Directory
}

struct DirectoryEntry: Codable {
    let name: String
    let path: String
    let entry_type: EntryType
    let size_bytes: UInt64
}

struct DirectorySnapshot: Codable {
    let path: String
    let entries: [DirectoryEntry]
}

struct LayoutNode: Codable, Identifiable {
    let id: UInt32
    let name: String
    let path: String
    let entry_type: EntryType
    let x: Float
    let y: Float
    let radius: Float
    let is_center: Bool
}

struct LayoutEdge: Codable {
    let from_id: UInt32
    let to_id: UInt32
}

struct LayoutModel: Codable {
    let center_id: UInt32
    let nodes: [LayoutNode]
    let edges: [LayoutEdge]
}

struct LayoutConfig: Codable {
    let min_child_radius: Float
    let max_child_radius: Float
    let base_ring_padding: Float
    let ring_step: Float
    let min_node_gap: Float

    static let `default` = LayoutConfig(
        min_child_radius: 32,
        max_child_radius: 39.36,
        base_ring_padding: 16,
        ring_step: 10,
        min_node_gap: 8
    )
}
