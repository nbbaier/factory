// swift-tools-version: 5.10
import PackageDescription

let package = Package(
    name: "Factory",
    platforms: [.macOS(.v14)],
    targets: [
        .executableTarget(name: "Factory", path: "Sources/Factory"),
    ]
)
