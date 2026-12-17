package dev.rgdevment.tisty

import android.accounts.Account
import android.app.Activity
import androidx.activity.result.ActivityResult
import androidx.activity.result.IntentSenderRequest
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.android.gms.auth.api.identity.AuthorizationRequest
import com.google.android.gms.auth.api.identity.AuthorizationResult
import com.google.android.gms.auth.api.identity.ClearTokenRequest
import com.google.android.gms.auth.api.identity.Identity
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.android.gms.common.api.ApiException
import com.google.android.gms.common.api.CommonStatusCodes
import com.google.android.gms.common.api.Scope

@InvokeArg
class Asked {
    lateinit var scope: String
    var account: String? = null
    var interactive: Boolean = false
    var stale: String? = null
}

// Google lets an Android app into Drive through Play services, matched by its package and signature:
// no page, no redirect and no lasting token on the phone, only a short one asked again when it runs out.
@TauriPlugin
class GooglePlugin(private val activity: Activity) : Plugin(activity) {
    private fun withServices(): Boolean =
        GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(activity) == ConnectionResult.SUCCESS

    // A phone without Play services cannot reach Drive this way, and the screen says so before anything opens.
    @Command
    fun available(invoke: Invoke) {
        invoke.resolve(JSObject().put("available", withServices()))
    }

    @Command
    fun token(invoke: Invoke) {
        if (!withServices()) {
            invoke.reject("this phone has no Google Play services", "noServices")
            return
        }
        val said = invoke.parseArgs(Asked::class.java)
        val stale = said.stale?.takeIf { it.isNotEmpty() }
        if (stale == null) {
            authorized(invoke, said)
            return
        }
        // Play services hands back the token it holds until told it is spent, so the one Drive refused goes first.
        Identity.getAuthorizationClient(activity)
            .clearToken(ClearTokenRequest.builder().setToken(stale).build())
            .addOnCompleteListener { authorized(invoke, said) }
    }

    private fun authorized(invoke: Invoke, said: Asked) {
        val request = AuthorizationRequest.builder().setRequestedScopes(listOf(Scope(said.scope)))
        said.account?.takeIf { it.isNotEmpty() }?.let { request.setAccount(Account(it, "com.google")) }
        Identity.getAuthorizationClient(activity)
            .authorize(request.build())
            .addOnSuccessListener { result ->
                val pending = result.pendingIntent
                when {
                    !result.hasResolution() -> granted(invoke, result, said.scope)
                    !said.interactive || pending == null ->
                        invoke.reject("the person has to allow Tisty again", "lost")
                    else -> startIntentSenderForResult(
                        invoke,
                        IntentSenderRequest.Builder(pending.intentSender).build(),
                        "allowed"
                    )
                }
            }
            .addOnFailureListener { e -> refused(invoke, e) }
    }

    @ActivityCallback
    fun allowed(invoke: Invoke, result: ActivityResult) {
        try {
            val said = Identity.getAuthorizationClient(activity).getAuthorizationResultFromIntent(result.data)
            granted(invoke, said, invoke.parseArgs(Asked::class.java).scope)
        } catch (e: Exception) {
            refused(invoke, e)
        }
    }

    private fun granted(invoke: Invoke, result: AuthorizationResult, scope: String) {
        val token = result.accessToken
        if (token.isNullOrEmpty() || scope !in result.grantedScopes) {
            invoke.reject("Google gave no access to Tisty's own space in Drive", "lost")
            return
        }
        invoke.resolve(JSObject().put("access", token))
    }

    // Saying no, or closing the sheet, is told apart from a fault so the screen words it plainly.
    private fun refused(invoke: Invoke, e: Exception) {
        val code = (e as? ApiException)?.statusCode
        when (code) {
            CommonStatusCodes.CANCELED -> invoke.reject("the person closed it", "lost")
            CommonStatusCodes.DEVELOPER_ERROR ->
                invoke.reject("Google does not know this app's package and signature", "notOffered")
            else -> invoke.reject("Google did not answer: ${code ?: e.javaClass.simpleName}", "broke")
        }
    }
}
