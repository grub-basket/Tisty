package dev.rgdevment.tisty

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.browser.customtabs.CustomTabsIntent
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class Page {
    lateinit var url: String
}

// A sign-in opens in the person's own browser, never in the app's webview; its answer comes back as a link to the app.
@TauriPlugin
class SignInPlugin(private val activity: Activity) : Plugin(activity) {
    private val scheme = "dev.rgdevment.tisty"
    private val host = "auth"

    @Volatile
    private var returned: String? = null

    // Set while the page is open; the app back in front with no link means the person closed it.
    @Volatile
    private var browsing = false

    @Volatile
    private var closed = false

    // A link that started the app after Android let it go is read here, and dropped by Rust if no sign-in waits on it.
    override fun load(webView: WebView) {
        super.load(webView)
        heard(activity.intent)
    }

    override fun onNewIntent(intent: Intent) {
        heard(intent)
    }

    // Android hands a link over before it resumes the activity, so a resume with none is a page left unfinished.
    override fun onResume(activity: AppCompatActivity) {
        if (browsing && returned == null) {
            closed = true
        }
        browsing = false
    }

    private fun heard(intent: Intent?) {
        val link = intent?.data ?: return
        if (intent.action == Intent.ACTION_VIEW && link.scheme == scheme && link.host == host) {
            returned = link.toString()
            intent.data = null
        }
    }

    @Command
    fun browse(invoke: Invoke) {
        val page = invoke.parseArgs(Page::class.java)
        val asked = Uri.parse(page.url)
        if (asked.scheme != "https") {
            invoke.reject("only an https page opens to sign in", "broke")
            return
        }
        returned = null
        closed = false
        try {
            browsing = true
            CustomTabsIntent.Builder().build().launchUrl(activity, asked)
            invoke.resolve()
        } catch (e: ActivityNotFoundException) {
            browsing = false
            invoke.reject("no browser opens it", "noBrowser")
        }
    }

    @Command
    fun returned(invoke: Invoke) {
        val said = returned
        val left = closed
        returned = null
        closed = false
        invoke.resolve(JSObject().put("url", said ?: "").put("closed", left && said == null))
    }
}
