import Foundation

@_silgen_name("layout_snapshot_json_with_config")
private func layout_snapshot_json_with_config(
    _ snapshot_json: UnsafePointer<CChar>?,
    _ config_json: UnsafePointer<CChar>?,
    _ center_radius: Float
) -> UnsafeMutablePointer<CChar>?

@_silgen_name("free_c_string")
private func free_c_string(_ ptr: UnsafeMutablePointer<CChar>?)

enum LayoutEngineError: Error {
    case invalidSnapshot
    case ffiFailure
    case decodeFailure
}

struct LayoutEngine {
    func layout(
        snapshot: DirectorySnapshot,
        centerRadius: Float,
        config: LayoutConfig = .default
    ) throws -> LayoutModel {
        let encoder = JSONEncoder()
        let data = try encoder.encode(snapshot)
        guard let jsonString = String(data: data, encoding: .utf8) else {
            throw LayoutEngineError.invalidSnapshot
        }

        let configData = try encoder.encode(config)
        guard let configString = String(data: configData, encoding: .utf8) else {
            throw LayoutEngineError.invalidSnapshot
        }

        let resultPtr = jsonString.withCString { snapshotCString in
            configString.withCString { configCString in
                layout_snapshot_json_with_config(snapshotCString, configCString, centerRadius)
            }
        }

        guard let resultPtr else {
            throw LayoutEngineError.ffiFailure
        }

        let resultString = String(cString: resultPtr)
        free_c_string(resultPtr)

        guard let resultData = resultString.data(using: .utf8) else {
            throw LayoutEngineError.decodeFailure
        }

        let decoder = JSONDecoder()
        return try decoder.decode(LayoutModel.self, from: resultData)
    }
}
