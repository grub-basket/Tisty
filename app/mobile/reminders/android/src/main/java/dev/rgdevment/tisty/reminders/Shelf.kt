package dev.rgdevment.tisty.reminders

import android.content.Context
import org.json.JSONObject

data class Ring(
    val key: String,
    val atMillis: Long,
    val heading: String,
    val title: String,
    val task: String,
    val heard: Boolean,
) {
    fun json(): String = JSONObject()
        .put("key", key)
        .put("at", atMillis)
        .put("heading", heading)
        .put("title", title)
        .put("task", task)
        .put("heard", heard)
        .toString()

    companion object {
        fun of(json: String): Ring? = try {
            val read = JSONObject(json)
            Ring(
                read.getString("key"),
                read.getLong("at"),
                read.getString("heading"),
                read.getString("title"),
                read.getString("task"),
                read.getBoolean("heard"),
            )
        } catch (e: Exception) {
            null
        }
    }
}

// With Tisty closed the receivers know a ring only from here; a ring leaves once it rang.
object Shelf {
    private const val NAME = "tisty-reminders"
    private const val TAPPED_NAME = "tisty-reminders-tapped"
    private const val TAPPED = "task"

    private fun prefs(context: Context) = context.getSharedPreferences(NAME, Context.MODE_PRIVATE)

    private fun taps(context: Context) = context.getSharedPreferences(TAPPED_NAME, Context.MODE_PRIVATE)

    fun tapped(context: Context, task: String) {
        taps(context).edit().putString(TAPPED, task).commit()
    }

    fun takeTapped(context: Context): String? {
        val task = taps(context).getString(TAPPED, null) ?: return null
        taps(context).edit().remove(TAPPED).commit()
        return task
    }

    fun peekTapped(context: Context): String? = taps(context).getString(TAPPED, null)

    fun all(context: Context): List<Ring> {
        val read = prefs(context).all.mapValues { (_, value) -> (value as? String)?.let(Ring::of) }
        val unread = read.filterValues { it == null }.keys
        if (unread.isNotEmpty()) {
            remove(context, unread)
        }
        return read.values.filterNotNull()
    }

    fun get(context: Context, key: String): Ring? =
        prefs(context).getString(key, null)?.let(Ring::of)

    fun put(context: Context, ring: Ring) {
        prefs(context).edit().putString(ring.key, ring.json()).commit()
    }

    fun remove(context: Context, keys: Collection<String>) {
        val edit = prefs(context).edit()
        keys.forEach { edit.remove(it) }
        edit.commit()
    }
}
