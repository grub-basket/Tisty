package dev.rgdevment.tisty.reminders

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import java.util.Locale

object Alarms {
    const val TASK = "dev.rgdevment.tisty.reminders.TASK"
    private const val RING = "dev.rgdevment.tisty.reminders.RING"
    private const val RING_IDLE = "dev.rgdevment.tisty.reminders.RING_IDLE"
    private const val KEY = "key"
    private const val HEARD = "tisty-reminders"
    private const val QUIET = "tisty-reminders-quiet"
    private const val STALE_MS = 12L * 60 * 60 * 1000
    private const val SOON_MS = 1000L

    // Without the exact grant, an inexact alarm's window grows with its distance; ten minutes is Android's floor.
    private const val WINDOW_MS = 10L * 60 * 1000

    private fun manager(context: Context) = context.getSystemService(AlarmManager::class.java)

    fun exact(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S || manager(context).canScheduleExactAlarms()

    fun shows(context: Context): Boolean = NotificationManagerCompat.from(context).areNotificationsEnabled()

    // The key rides in the data so each ring is its own PendingIntent and cancelling one leaves the rest.
    private fun ringing(context: Context, key: String, flags: Int, action: String = RING): PendingIntent? {
        val intent = Intent(context, RingReceiver::class.java)
            .setAction(action)
            .setData(Uri.fromParts("tisty-ring", key, null))
            .putExtra(KEY, key)
        return PendingIntent.getBroadcast(context, 0, intent, flags or PendingIntent.FLAG_IMMUTABLE)
    }

    fun book(context: Context, ring: Ring, now: Long = System.currentTimeMillis()): Boolean {
        if (now - ring.atMillis > STALE_MS) {
            return false
        }
        val at = maxOf(ring.atMillis, now + SOON_MS)
        try {
            if (exact(context)) {
                val pending = ringing(context, ring.key, PendingIntent.FLAG_UPDATE_CURRENT) ?: return false
                manager(context).setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending)
            } else {
                inexact(context, ring.key, at)
            }
        } catch (e: SecurityException) {
            inexact(context, ring.key, at)
        }
        return true
    }

    // A window alarm waits out Doze, so a second one that may ring in Doze backs it; whichever comes first rings.
    private fun inexact(context: Context, key: String, at: Long) {
        val alarms = manager(context)
        ringing(context, key, PendingIntent.FLAG_UPDATE_CURRENT)?.let {
            alarms.setWindow(AlarmManager.RTC_WAKEUP, at, WINDOW_MS, it)
        }
        ringing(context, key, PendingIntent.FLAG_UPDATE_CURRENT, RING_IDLE)?.let {
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, it)
        }
    }

    fun unbook(context: Context, key: String) {
        listOf(RING, RING_IDLE).forEach { action ->
            ringing(context, key, PendingIntent.FLAG_NO_CREATE, action)?.let {
                manager(context).cancel(it)
                it.cancel()
            }
        }
    }

    fun restore(context: Context) {
        val now = System.currentTimeMillis()
        val dropped = Shelf.all(context).filterNot { book(context, it, now) }.map { it.key }
        if (dropped.isNotEmpty()) {
            Shelf.remove(context, dropped)
        }
    }

    fun keyOf(intent: Intent): String? = intent.getStringExtra(KEY)

    private fun spanish(): Boolean = Locale.getDefault().language == "es"

    private fun channels(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val heard = NotificationChannel(
            HEARD,
            if (spanish()) "Recordatorios" else "Reminders",
            NotificationManager.IMPORTANCE_HIGH,
        )
        val quiet = NotificationChannel(
            QUIET,
            if (spanish()) "Recordatorios sin sonido" else "Silent reminders",
            NotificationManager.IMPORTANCE_DEFAULT,
        ).apply { setSound(null, null) }
        manager.createNotificationChannels(listOf(heard, quiet))
    }

    private fun tapped(context: Context, task: String): PendingIntent {
        val open = Intent(context, OpenTaskActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_NO_HISTORY)
            .setData(Uri.fromParts("tisty-task", task, null))
            .putExtra(TASK, task)
        return PendingIntent.getActivity(
            context,
            0,
            open,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    fun ring(context: Context, ring: Ring) {
        if (!shows(context)) {
            return
        }
        channels(context)
        val notice = NotificationCompat.Builder(context, if (ring.heard) HEARD else QUIET)
            .setSmallIcon(R.drawable.ic_tisty_reminder)
            .setContentTitle(ring.heading)
            .setContentText(ring.title)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setWhen(ring.atMillis)
            .setShowWhen(true)
            .setAutoCancel(true)
            .setContentIntent(tapped(context, ring.task))
            .build()
        try {
            NotificationManagerCompat.from(context).notify(ring.key, 0, notice)
        } catch (e: SecurityException) {
            return
        }
    }
}
