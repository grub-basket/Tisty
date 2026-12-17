package dev.rgdevment.tisty.reminders

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class RingReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val key = Alarms.keyOf(intent) ?: return
        val ring = Shelf.get(context, key) ?: return
        Alarms.ring(context, ring)
        Shelf.remove(context, listOf(key))
    }
}

// Android drops every alarm on a restart and when the exact-alarm grant changes.
class RestoreReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            EXACT_GRANT_CHANGED -> Alarms.restore(context)
        }
    }

    private companion object {
        const val EXACT_GRANT_CHANGED = "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED"
    }
}
