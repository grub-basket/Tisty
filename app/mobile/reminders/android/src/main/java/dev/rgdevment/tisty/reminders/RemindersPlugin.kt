package dev.rgdevment.tisty.reminders

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.webkit.WebView
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.util.Locale

@InvokeArg
class Booked {
    lateinit var key: String
    var at: Long = 0
    lateinit var heading: String
    lateinit var title: String
    lateinit var task: String
    var heard: Boolean = true
}

@InvokeArg
class Keys {
    var keys: List<String> = emptyList()
}

@TauriPlugin(
    permissions = [
        Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = RemindersPlugin.NOTIFICATIONS),
    ],
)
class RemindersPlugin(private val activity: Activity) : Plugin(activity) {
    // A force-stop or a revoked exact-alarm grant empties AlarmManager but leaves the shelf.
    override fun load(webView: WebView) {
        Alarms.restore(activity)
    }

    override fun onResume() {
        val task = Shelf.peekTapped(activity) ?: return
        trigger("opened", JSObject().put("task", task))
    }

    private fun notifications(): String = when {
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU -> PermissionState.GRANTED.toString()
        getPermissionState(NOTIFICATIONS) == PermissionState.PROMPT_WITH_RATIONALE -> PermissionState.PROMPT.toString()
        else -> (getPermissionState(NOTIFICATIONS) ?: PermissionState.PROMPT).toString()
    }

    private fun standing(): JSObject = JSObject()
        .put("notifications", notifications())
        .put("shows", Alarms.shows(activity))
        .put("exact", Alarms.exact(activity))
        .put("language", Locale.getDefault().language)

    @Command
    fun standing(invoke: Invoke) {
        invoke.resolve(standing())
    }

    @Command
    fun ask(invoke: Invoke) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            getPermissionState(NOTIFICATIONS) == PermissionState.GRANTED
        ) {
            invoke.resolve(standing())
            return
        }
        requestPermissionForAlias(NOTIFICATIONS, invoke, "asked")
    }

    @PermissionCallback
    private fun asked(invoke: Invoke) {
        invoke.resolve(standing())
    }

    @Command
    fun askExact(invoke: Invoke) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && !Alarms.exact(activity)) {
            val page = Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:${activity.packageName}"))
            activity.startActivity(page)
        }
        invoke.resolve()
    }

    @Command
    fun pending(invoke: Invoke) {
        val keys = JSArray()
        Shelf.all(activity).forEach { keys.put(it.key) }
        invoke.resolve(JSObject().put("keys", keys))
    }

    @Command
    fun cancel(invoke: Invoke) {
        val keys = invoke.parseArgs(Keys::class.java).keys
        keys.forEach { Alarms.unbook(activity, it) }
        Shelf.remove(activity, keys)
        invoke.resolve()
    }

    @Command
    fun add(invoke: Invoke) {
        val booked = invoke.parseArgs(Booked::class.java)
        val ring = Ring(booked.key, booked.at, booked.heading, booked.title, booked.task, booked.heard)
        Shelf.put(activity, ring)
        val held = Alarms.book(activity, ring)
        if (!held) {
            Shelf.remove(activity, listOf(ring.key))
        }
        invoke.resolve(JSObject().put("held", held))
    }

    @Command
    fun opened(invoke: Invoke) {
        invoke.resolve(JSObject().put("task", Shelf.takeTapped(activity)))
    }

    companion object {
        const val NOTIFICATIONS = "notifications"
    }
}
