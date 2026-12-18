import Foundation
import Tauri
import UserNotifications

struct Booked: Decodable {
  let key: String
  let at: Int64
  let heading: String
  let title: String
  let task: String
  let heard: Bool
}

struct Keys: Decodable {
  let keys: [String]
}

struct Standing: Encodable {
  let notifications: String
  let shows: Bool
  let exact: Bool
  let language: String
}

struct Opened: Encodable {
  let task: String?
}

// Answers once: with the center's answer, or with `late` if the center keeps quiet past `wait`.
// Rust waits on every call with no end, and right after a restart the center can take a minute.
final class Once<T> {
  private let lock = NSLock()
  private var done = false
  private let answer: (T) -> Void

  init(wait: TimeInterval, late: @escaping () -> T, answer: @escaping (T) -> Void) {
    self.answer = answer
    DispatchQueue.global().asyncAfter(deadline: .now() + wait) { [self] in
      give(late())
    }
  }

  func give(_ said: T) {
    lock.lock()
    let first = !done
    done = true
    lock.unlock()
    if first {
      answer(said)
    }
  }
}

// The notification center is the shelf: it keeps what was booked across a restart and drops a ring
// once it rang, so `pending` reads it and nothing else is stored but the tapped task.
class RemindersPlugin: Plugin {
  private let center = UNUserNotificationCenter.current()
  private let staleMs: Int64 = 12 * 60 * 60 * 1000
  private let soonMs: Int64 = 1000
  private let wait: TimeInterval = 5

  override init() {
    super.init()
    Taps.shared.plugin = self
  }

  private func language() -> String {
    let said = Locale.preferredLanguages.first ?? "en"
    return String(said.prefix(2))
  }

  // Reading the settings never asks the person: only `ask` does, from a tap in Settings.
  // A center that keeps quiet gives nil: Rust reads it as not showing, and the page keeps what it knew.
  private func standing(_ answer: @escaping (Standing?) -> Void) {
    let language = language()
    let once = Once<Standing?>(wait: wait, late: { nil }, answer: answer)
    center.getNotificationSettings { settings in
      let notifications: String
      let shows: Bool
      switch settings.authorizationStatus {
      case .notDetermined:
        notifications = "prompt"
        shows = false
      case .denied:
        notifications = "denied"
        shows = false
      default:
        notifications = "granted"
        shows = true
      }
      once.give(
        Standing(notifications: notifications, shows: shows, exact: true, language: language))
    }
  }

  private func said(_ invoke: Invoke) -> (Standing?) -> Void {
    { standing in
      guard let standing = standing else {
        invoke.reject("the notification center did not answer", code: "broke")
        return
      }
      invoke.resolve(standing)
    }
  }

  @objc public func standing(_ invoke: Invoke) {
    standing(said(invoke))
  }

  @objc public func ask(_ invoke: Invoke) {
    center.requestAuthorization(options: [.alert, .sound]) { [self] _, _ in
      standing(said(invoke))
    }
  }

  // iOS rings a notification at its minute: there is no grant to ask for.
  @objc public func askExact(_ invoke: Invoke) {
    invoke.resolve()
  }

  @objc public func pending(_ invoke: Invoke) {
    let once = Once<[String]?>(
      wait: wait, late: { nil },
      answer: { keys in
        guard let keys = keys else {
          invoke.reject("the notification center did not answer", code: "broke")
          return
        }
        invoke.resolve(["keys": keys])
      })
    center.getPendingNotificationRequests { requests in
      once.give(requests.map { $0.identifier })
    }
  }

  @objc public func cancel(_ invoke: Invoke) {
    do {
      let keys = try invoke.parseArgs(Keys.self).keys
      center.removePendingNotificationRequests(withIdentifiers: keys)
      invoke.resolve()
    } catch {
      invoke.reject("the reminders could not be read: \(error)", code: "broke")
    }
  }

  @objc public func add(_ invoke: Invoke) {
    let booked: Booked
    do {
      booked = try invoke.parseArgs(Booked.self)
    } catch {
      invoke.reject("the reminder could not be read: \(error)", code: "broke")
      return
    }
    let now = Int64(Date().timeIntervalSince1970 * 1000)
    if now - booked.at > staleMs {
      invoke.resolve(["held": false])
      return
    }
    // A trigger at zero seconds or less throws, so a ring just past goes a moment from now.
    let after = TimeInterval(max(booked.at - now, soonMs)) / 1000
    let content = UNMutableNotificationContent()
    content.title = booked.heading
    content.body = booked.title
    content.sound = booked.heard ? .default : nil
    content.userInfo = ["task": booked.task]
    content.threadIdentifier = "tisty-reminders"
    let request = UNNotificationRequest(
      identifier: booked.key,
      content: content,
      trigger: UNTimeIntervalNotificationTrigger(timeInterval: after, repeats: false))
    let once = Once<Bool>(
      wait: wait, late: { false }, answer: { held in invoke.resolve(["held": held]) })
    center.add(request) { error in
      once.give(error == nil)
    }
  }

  @objc public func opened(_ invoke: Invoke) {
    invoke.resolve(Opened(task: Taps.shared.take()))
  }

  fileprivate func tapped(_ task: String) {
    trigger("opened", data: ["task": task])
  }
}

// The center's delegate, set as the plugin loads during launch, so a tap that started Tisty reaches it.
// It keeps the tapped task until the page takes it, as Android's OpenTaskActivity does.
final class Taps: NSObject, UNUserNotificationCenterDelegate {
  static let shared = Taps()
  private static let tappedKey = "tisty-reminders-tapped"
  weak var plugin: RemindersPlugin?

  override init() {
    super.init()
    UNUserNotificationCenter.current().delegate = self
  }

  func take() -> String? {
    let kept = UserDefaults.standard
    guard let task = kept.string(forKey: Self.tappedKey) else {
      return nil
    }
    kept.removeObject(forKey: Self.tappedKey)
    return task
  }

  // With Tisty open a ring still shows and sounds, as on Android.
  func userNotificationCenter(
    _ center: UNUserNotificationCenter, willPresent notification: UNNotification,
    withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
  ) {
    // The app needs iOS 15, but a plain cargo build compiles this at Tauri's floor, iOS 13.
    var shown: UNNotificationPresentationOptions = [.alert]
    if #available(iOS 14.0, *) {
      shown = [.banner, .list]
    }
    if notification.request.content.sound != nil {
      shown.insert(.sound)
    }
    completionHandler(shown)
  }

  func userNotificationCenter(
    _ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
    withCompletionHandler completionHandler: @escaping () -> Void
  ) {
    if response.actionIdentifier == UNNotificationDefaultActionIdentifier,
      let task = response.notification.request.content.userInfo["task"] as? String
    {
      UserDefaults.standard.set(task, forKey: Self.tappedKey)
      plugin?.tapped(task)
    }
    completionHandler()
  }
}

@_cdecl("init_plugin_tisty_reminders")
public func initPlugin() -> Plugin {
  return RemindersPlugin()
}
