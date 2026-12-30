package io.github.pr0xcity.strevo

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import org.json.JSONArray
import org.json.JSONObject

private const val CHANNEL = "reminders"
private const val LIST = "list"
private const val STALE_MILLIS = 3 * 60 * 60 * 1000L

class Reminders(private val c: Context) {
  private val kept = c.getSharedPreferences("reminders", Context.MODE_PRIVATE)

  fun keep(l: Array<ReminderArgs>) {
    val a = JSONArray()
    for (r in l) {
      val o = JSONObject()
      o.put("id", r.id).put("at", r.at).put("title", r.title).put("text", r.text)
      a.put(o)
    }
    kept.edit().putString(LIST, a.toString()).commit()
    setNext(a)
  }

  fun isMuted(): Boolean = !NotificationManagerCompat.from(c).areNotificationsEnabled()

  fun openSettings(a: Activity) {
    val i = if (Build.VERSION.SDK_INT >= 26) {
      Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
        .putExtra(Settings.EXTRA_APP_PACKAGE, c.packageName)
    } else {
      Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:${c.packageName}"))
    }
    a.startActivity(i)
  }

  fun showDue() {
    val now = System.currentTimeMillis()
    val left = JSONArray()
    val a = JSONArray(kept.getString(LIST, "[]"))
    for (k in 0 until a.length()) {
      val o = a.getJSONObject(k)
      val at = o.getLong("at")
      if (at > now) left.put(o) else if (at > now - STALE_MILLIS) show(o)
    }
    kept.edit().putString(LIST, left.toString()).commit()
    setNext(left)
  }

  private fun setNext(a: JSONArray) {
    val m = c.getSystemService(Context.ALARM_SERVICE) as AlarmManager
    val i = Intent(c, ReminderReceiver::class.java)
    val p = PendingIntent.getBroadcast(c, 0, i, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    m.cancel(p)
    if (a.length() > 0) {
      m.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, a.getJSONObject(0).getLong("at"), p)
    }
  }

  @SuppressLint("MissingPermission")
  private fun show(o: JSONObject) {
    val m = NotificationManagerCompat.from(c)
    if (!m.areNotificationsEnabled()) return
    if (Build.VERSION.SDK_INT >= 26) {
      val h = NotificationChannel(CHANNEL, "Reminders", NotificationManager.IMPORTANCE_DEFAULT)
      m.createNotificationChannel(h)
    }
    val i = Intent(c, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    val p = PendingIntent.getActivity(c, 0, i, PendingIntent.FLAG_IMMUTABLE)
    val text = o.getString("text")
    val n = NotificationCompat.Builder(c, CHANNEL)
      .setSmallIcon(R.drawable.ic_notice)
      .setColor(0xFFE6B06A.toInt())
      .setContentTitle(o.getString("title"))
      .setContentText(text)
      .setStyle(NotificationCompat.BigTextStyle().bigText(text))
      .setContentIntent(p)
      .setAutoCancel(true)
      .build()
    val id = o.getString("id")
    m.notify(if (id.startsWith("day ")) "day" else id, 1, n)
  }
}

class ReminderReceiver : BroadcastReceiver() {
  override fun onReceive(c: Context, i: Intent) {
    Reminders(c).showDue()
  }
}
