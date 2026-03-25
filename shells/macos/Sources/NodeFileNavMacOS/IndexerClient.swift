import Foundation
import Darwin

struct IndexerClient {
    private let socketPath = "/tmp/node_file_nav_indexer.sock"
    private let timeout: TimeInterval = 0.5

    func getSnapshot(path: String) -> DirectorySnapshot? {
        let requestId = UUID().uuidString
        let request = [
            "id": requestId,
            "type": "GetSnapshot",
            "payload": ["path": path]
        ] as [String: Any]

        guard let response = send(request: request) else {
            return nil
        }

        if let responseId = response["id"] as? String, responseId != requestId {
            return nil
        }

        guard let type = response["type"] as? String else {
            return nil
        }

        if type == "Error" {
            return nil
        }

        if type == "GetSnapshot", let ok = response["ok"] as? [String: Any] {
            do {
                let data = try JSONSerialization.data(withJSONObject: ok, options: [])
                return try JSONDecoder().decode(DirectorySnapshot.self, from: data)
            } catch {
                return nil
            }
        }

        return nil
    }

    private func send(request: [String: Any]) -> [String: Any]? {
        guard let data = try? JSONSerialization.data(withJSONObject: request, options: []) else {
            return nil
        }

        guard let responseLine = sendLine(data: data) else {
            return nil
        }

        guard let responseData = responseLine.data(using: .utf8) else {
            return nil
        }

        return (try? JSONSerialization.jsonObject(with: responseData, options: [])) as? [String: Any]
    }

    private func sendLine(data: Data) -> String? {
        let fd = socket(AF_UNIX, SOCK_STREAM, 0)
        if fd < 0 {
            return nil
        }
        defer { close(fd) }

        var addr = sockaddr_un()
        addr.sun_family = sa_family_t(AF_UNIX)
        let maxLen = MemoryLayout.size(ofValue: addr.sun_path)
        _ = socketPath.withCString { cstr in
            strncpy(&addr.sun_path.0, cstr, maxLen - 1)
        }

        let addrLen = socklen_t(MemoryLayout<sockaddr_un>.size)
        let result = withUnsafePointer(to: &addr) { ptr in
            ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sockAddr in
                connect(fd, sockAddr, addrLen)
            }
        }

        if result != 0 {
            return nil
        }

        let seconds = Int(timeout)
        let micros = Int32((timeout - floor(timeout)) * 1_000_000)
        var tv = timeval(tv_sec: seconds, tv_usec: micros)
        setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

        var bytes = [UInt8](data)
        bytes.append(0x0A)
        let writeResult = bytes.withUnsafeBytes { buffer in
            Darwin.write(fd, buffer.baseAddress, buffer.count)
        }
        if writeResult <= 0 {
            return nil
        }

        var buffer = [UInt8](repeating: 0, count: 4096)
        var received = Data()
        while true {
            let count = Darwin.read(fd, &buffer, buffer.count)
            if count > 0 {
                received.append(buffer, count: count)
                if received.contains(0x0A) {
                    break
                }
            } else {
                break
            }
        }

        guard let line = String(data: received, encoding: .utf8) else {
            return nil
        }
        let trimmed = line.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }
}
