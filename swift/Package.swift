// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFluidFriction",
    products: [
        .library(name: "RiceMathFluidFriction", targets: ["RiceMathFluidFriction"]),
        .executable(name: "RiceMathFluidFrictionExample", targets: ["RiceMathFluidFrictionExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFluidFriction", path: "Sources/CRiceMathFluidFriction"),
        .target(name: "RiceMathFluidFriction", dependencies: ["CRiceMathFluidFriction"]),
        .executableTarget(
            name: "RiceMathFluidFrictionExample",
            dependencies: ["RiceMathFluidFriction"]),
        .testTarget(
            name: "RiceMathFluidFrictionTests",
            dependencies: ["RiceMathFluidFriction"],
            path: "tests/RiceMathFluidFrictionTests"),
    ],
    swiftLanguageModes: [.v6]
)
