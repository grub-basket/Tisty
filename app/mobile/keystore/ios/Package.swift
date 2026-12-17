// swift-tools-version:5.3

import PackageDescription

let package = Package(
  name: "tisty-keystore",
  platforms: [
    .iOS(.v13),
  ],
  products: [
    .library(
      name: "tisty-keystore",
      type: .static,
      targets: ["TistyKeystore"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "TistyKeystore",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources/TistyKeystore")
  ]
)
