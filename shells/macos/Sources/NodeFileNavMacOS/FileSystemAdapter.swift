import Foundation

struct FileSystemAdapter {
    private let manager = FileManager.default
    private let indexerClient = IndexerClient()

    func snapshot(at path: String) throws -> DirectorySnapshot {
        if let snapshot = indexerClient.getSnapshot(path: path) {
            return snapshot
        }

        let url = URL(fileURLWithPath: path)
        let keys: [URLResourceKey] = [
            .isDirectoryKey,
            .fileSizeKey,
            .totalFileSizeKey,
            .totalFileAllocatedSizeKey
        ]

        let contents = try manager.contentsOfDirectory(
            at: url,
            includingPropertiesForKeys: keys,
            options: [.skipsHiddenFiles]
        )

        let entries: [DirectoryEntry] = contents.compactMap { itemURL in
            let values = try? itemURL.resourceValues(forKeys: Set(keys))
            let isDirectory = values?.isDirectory ?? false
            let size: UInt64
            if isDirectory {
                let total = values?.totalFileAllocatedSize ?? values?.totalFileSize ?? 0
                size = UInt64(total)
            } else {
                size = UInt64(values?.fileSize ?? 0)
            }

            return DirectoryEntry(
                name: itemURL.lastPathComponent,
                path: itemURL.path,
                entry_type: isDirectory ? .Directory : .File,
                size_bytes: size
            )
        }

        return DirectorySnapshot(path: path, entries: entries)
    }
}
