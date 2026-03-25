// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "NodeFileNavMacOS",
    platforms: [.macOS(.v13)],
    products: [
        .executable(name: "NodeFileNavMacOS", targets: ["NodeFileNavMacOS"])
    ],
    dependencies: [],
    targets: [
        .executableTarget(
            name: "NodeFileNavMacOS",
            dependencies: [],
            linkerSettings: [
                .unsafeFlags(["-L", "../../core/target/debug"]),
                .linkedLibrary("core_ffi")
            ]
        )
    ]
)
