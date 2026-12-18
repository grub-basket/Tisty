// swift-tools-version:5.3

import PackageDescription

let package = Package(
  name: "tisty-reminders",
  platforms: [
    .iOS(.v13),
  ],
  products: [
    .library(
      name: "tisty-reminders",
      type: .static,
      targets: ["TistyReminders"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "TistyReminders",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources/TistyReminders")
  ]
)
