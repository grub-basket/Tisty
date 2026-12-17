package dev.rgdevment.tisty

import android.app.Activity
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.Base64
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.security.KeyStore
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

@InvokeArg
class Bytes {
    lateinit var data: String
}

// Seals the phone's tokens under an AES key the Keystore never lets out; a key gone means what it sealed is lost.
@TauriPlugin
class KeystorePlugin(private val activity: Activity) : Plugin(activity) {
    private val alias = "tisty-tokens"
    private val ivBytes = 12
    private val tagBits = 128

    private fun keystore(): KeyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    private fun kept(): SecretKey? = keystore().getKey(alias, null) as SecretKey?

    @Synchronized
    private fun keyForSealing(): SecretKey = kept() ?: made()

    private fun made(): SecretKey {
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return generator.generateKey()
    }

    private fun answered(invoke: Invoke, bytes: ByteArray) {
        invoke.resolve(JSObject().put("data", Base64.encodeToString(bytes, Base64.NO_WRAP)))
    }

    @Command
    fun seal(invoke: Invoke) {
        try {
            val open = Base64.decode(invoke.parseArgs(Bytes::class.java).data, Base64.NO_WRAP)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, keyForSealing())
            answered(invoke, cipher.iv + cipher.doFinal(open))
        } catch (e: Exception) {
            invoke.reject("the Keystore did not seal: ${e.javaClass.simpleName}", "broke")
        }
    }

    @Command
    fun open(invoke: Invoke) {
        try {
            val sealed = Base64.decode(invoke.parseArgs(Bytes::class.java).data, Base64.NO_WRAP)
            val key = kept()
            if (key == null) {
                invoke.reject("the key that sealed it is gone", "lost")
                return
            }
            if (sealed.size <= ivBytes) {
                invoke.reject("what was sealed is too short", "broke")
                return
            }
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(tagBits, sealed, 0, ivBytes))
            answered(invoke, cipher.doFinal(sealed, ivBytes, sealed.size - ivBytes))
        } catch (e: KeyPermanentlyInvalidatedException) {
            invoke.reject("the key that sealed it is gone", "lost")
        } catch (e: AEADBadTagException) {
            invoke.reject("another key sealed it", "lost")
        } catch (e: Exception) {
            invoke.reject("the Keystore did not open: ${e.javaClass.simpleName}", "broke")
        }
    }

    @Command
    fun folders(invoke: Invoke) {
        invoke.resolve(
            JSObject()
                .put("files", activity.filesDir.absolutePath)
                .put("noBackup", activity.noBackupFilesDir.absolutePath)
                .put("cache", activity.cacheDir.absolutePath)
        )
    }
}
