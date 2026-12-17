import CryptoKit
import Foundation
import QuickLook
import Security
import Tauri
import UIKit

struct Bytes: Decodable {
  let data: String
}

struct Shown: Decodable {
  let path: String
}

class KeystorePlugin: Plugin {
  private let service = "dev.rgdevment.tisty"
  private let account = "tisty-tokens"
  private let nonceBytes = 12
  private let making = NSLock()
  private var shown: Preview?

  private func query() -> [String: Any] {
    [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: service,
      kSecAttrAccount as String: account,
    ]
  }

  private func kept() throws -> SymmetricKey? {
    var asked = query()
    asked[kSecReturnData as String] = true
    asked[kSecMatchLimit as String] = kSecMatchLimitOne
    var found: AnyObject?
    let status = SecItemCopyMatching(asked as CFDictionary, &found)
    if status == errSecItemNotFound {
      return nil
    }
    guard status == errSecSuccess, let bytes = found as? Data else {
      throw Refused.keychain(status)
    }
    return SymmetricKey(data: bytes)
  }

  // ThisDeviceOnly: a backup restored on another iPhone carries no key, so what it sealed reads as lost.
  private func made() throws -> SymmetricKey {
    let key = SymmetricKey(size: .bits256)
    var adding = query()
    adding[kSecValueData as String] = key.withUnsafeBytes { Data($0) }
    adding[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
    adding[kSecAttrSynchronizable as String] = false
    let status = SecItemAdd(adding as CFDictionary, nil)
    guard status == errSecSuccess else {
      throw Refused.keychain(status)
    }
    return key
  }

  private func keyForSealing() throws -> SymmetricKey {
    making.lock()
    defer { making.unlock() }
    return try kept() ?? made()
  }

  private func given(_ invoke: Invoke) throws -> Data {
    let args = try invoke.parseArgs(Bytes.self)
    guard let bytes = Data(base64Encoded: args.data) else {
      throw Refused.notBase64
    }
    return bytes
  }

  @objc public func seal(_ invoke: Invoke) {
    do {
      let open = try given(invoke)
      guard let sealed = try AES.GCM.seal(open, using: keyForSealing()).combined else {
        invoke.reject("the Keychain did not seal", code: "broke")
        return
      }
      invoke.resolve(["data": sealed.base64EncodedString()])
    } catch {
      invoke.reject("the Keychain did not seal: \(error)", code: "broke")
    }
  }

  @objc public func open(_ invoke: Invoke) {
    do {
      let sealed = try given(invoke)
      guard let key = try kept() else {
        invoke.reject("the key that sealed it is gone", code: "lost")
        return
      }
      guard sealed.count > nonceBytes else {
        invoke.reject("what was sealed is too short", code: "broke")
        return
      }
      let box = try AES.GCM.SealedBox(combined: sealed)
      do {
        let open = try AES.GCM.open(box, using: key)
        invoke.resolve(["data": open.base64EncodedString()])
      } catch CryptoKitError.authenticationFailure {
        invoke.reject("another key sealed it", code: "lost")
      }
    } catch {
      invoke.reject("the Keychain did not open: \(error)", code: "broke")
    }
  }

  @objc public func folders(_ invoke: Invoke) {
    do {
      let files = try setApart(
        FileManager.default.url(
          for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
      )
      let noBackup = try setApart(files.appendingPathComponent("no-backup", isDirectory: true))
      let cache = try FileManager.default.url(
        for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
      invoke.resolve([
        "files": files.path,
        "noBackup": noBackup.path,
        "cache": cache.path,
      ])
    } catch {
      invoke.reject("the app's folders could not be made: \(error)", code: "broke")
    }
  }

  private func setApart(_ folder: URL) throws -> URL {
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    var apart = folder
    var values = URLResourceValues()
    values.isExcludedFromBackup = true
    try apart.setResourceValues(values)
    return apart
  }

  @objc public func show(_ invoke: Invoke) {
    let path: String
    do {
      path = try invoke.parseArgs(Shown.self).path
    } catch {
      invoke.reject("it did not open: \(error)", code: "broke")
      return
    }
    let file = URL(fileURLWithPath: path)
    guard QLPreviewController.canPreview(file as QLPreviewItem) else {
      invoke.reject("no app opens it", code: "nothingOpensIt")
      return
    }
    DispatchQueue.main.async { [self] in
      guard let over = manager.viewController else {
        invoke.reject("there is no window to show it over", code: "broke")
        return
      }
      let preview = Preview(file)
      let viewing = QLPreviewController()
      viewing.dataSource = preview
      shown = preview
      over.present(viewing, animated: true)
      invoke.resolve()
    }
  }
}

final class Preview: NSObject, QLPreviewControllerDataSource {
  private let file: URL

  init(_ file: URL) {
    self.file = file
  }

  func numberOfPreviewItems(in controller: QLPreviewController) -> Int {
    1
  }

  func previewController(_ controller: QLPreviewController, previewItemAt index: Int)
    -> QLPreviewItem
  {
    file as QLPreviewItem
  }
}

enum Refused: Error {
  case keychain(OSStatus)
  case notBase64
}

@_cdecl("init_plugin_tisty_keystore")
public func initPlugin() -> Plugin {
  return KeystorePlugin()
}
