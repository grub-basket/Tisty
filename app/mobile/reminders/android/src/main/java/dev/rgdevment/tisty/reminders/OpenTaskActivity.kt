package dev.rgdevment.tisty.reminders

import android.app.Activity
import android.content.Intent
import android.os.Bundle

// Kept outside the plugin so a tap survives a cold start, before the page or the plugin exists.
class OpenTaskActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        intent.getStringExtra(Alarms.TASK)?.let { Shelf.tapped(this, it) }
        packageManager.getLaunchIntentForPackage(packageName)?.let {
            it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            startActivity(it)
        }
        finish()
    }
}
