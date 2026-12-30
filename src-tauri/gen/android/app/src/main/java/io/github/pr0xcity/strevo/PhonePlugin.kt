package io.github.pr0xcity.strevo

import android.Manifest
import android.app.Activity
import android.content.ActivityNotFoundException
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
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

private const val NETWORK = "network"
private const val NOTICES = "notices"
private const val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"
private const val NETWORK_SDK = 37

@InvokeArg
class SecretArgs {
  var name: String = ""
  var value: String = ""
}

@InvokeArg
class AddressArgs {
  var address: String = ""
}

@InvokeArg
class ReminderArgs {
  var id: String = ""
  var at: Long = 0
  var title: String = ""
  var text: String = ""
}

@InvokeArg
class RemindersArgs {
  var list: Array<ReminderArgs> = emptyArray()
}

@TauriPlugin(
  permissions = [
    Permission(strings = [LOCAL_NETWORK], alias = NETWORK),
    Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = NOTICES),
  ]
)
class PhonePlugin(private val activity: Activity) : Plugin(activity) {
  private fun answer(invoke: Invoke, value: Any) {
    val r = JSObject()
    r.put("value", value)
    invoke.resolve(r)
  }

  @Command
  fun writeSecret(invoke: Invoke) {
    val a = invoke.parseArgs(SecretArgs::class.java)
    Vault(activity).write(a.name, a.value)
    answer(invoke, true)
  }

  @Command
  fun readSecret(invoke: Invoke) {
    answer(invoke, Vault(activity).read(invoke.parseArgs(SecretArgs::class.java).name))
  }

  @Command
  fun deleteSecret(invoke: Invoke) {
    Vault(activity).delete(invoke.parseArgs(SecretArgs::class.java).name)
    answer(invoke, true)
  }

  @Command
  fun deviceName(invoke: Invoke) {
    val n = Settings.Global.getString(activity.contentResolver, Settings.Global.DEVICE_NAME)
    answer(invoke, n ?: Build.MODEL)
  }

  @Command
  fun setReminders(invoke: Invoke) {
    val l = invoke.parseArgs(RemindersArgs::class.java).list
    Reminders(activity).keep(l)
    answer(invoke, true)
  }

  @Command
  fun isMuted(invoke: Invoke) {
    answer(invoke, Reminders(activity).isMuted())
  }

  @Command
  fun topInset(invoke: Invoke) {
    answer(invoke, (activity as MainActivity).topInset())
  }

  @Command
  fun leave(invoke: Invoke) {
    activity.moveTaskToBack(true)
    answer(invoke, true)
  }

  @Command
  fun openAddress(invoke: Invoke) {
    val a = Uri.parse(invoke.parseArgs(AddressArgs::class.java).address)
    if (a.scheme != "https") {
      answer(invoke, false)
      return
    }
    val i = Intent(Intent.ACTION_VIEW, a).addCategory(Intent.CATEGORY_BROWSABLE)
    try {
      activity.startActivity(i)
      answer(invoke, true)
    } catch (_: ActivityNotFoundException) {
      answer(invoke, false)
    }
  }

  @Command
  fun askNetwork(invoke: Invoke) {
    ask(invoke, NETWORK, NETWORK_SDK)
  }

  @Command
  fun askNotifications(invoke: Invoke) {
    if (Build.VERSION.SDK_INT >= 33 && getPermissionState(NOTICES) == PermissionState.DENIED) {
      Reminders(activity).openSettings(activity)
      answer(invoke, false)
      return
    }
    ask(invoke, NOTICES, 33)
  }

  private fun ask(invoke: Invoke, alias: String, since: Int) {
    if (Build.VERSION.SDK_INT < since || getPermissionState(alias) == PermissionState.GRANTED) {
      answer(invoke, true)
    } else {
      requestPermissionForAlias(alias, invoke, "answered")
    }
  }

  @PermissionCallback
  fun answered(invoke: Invoke) {
    val alias = if (invoke.command == "askNetwork") NETWORK else NOTICES
    answer(invoke, getPermissionState(alias) == PermissionState.GRANTED)
  }
}
