package io.github.pr0xcity.strevo

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val STORE = "AndroidKeyStore"
private const val ALIAS = "strevo"
private const val CIPHER = "AES/GCM/NoPadding"
private const val IV_BYTES = 12
private const val TAG_BITS = 128

class Vault(c: Context) {
  private val kept = c.getSharedPreferences("vault", Context.MODE_PRIVATE)

  private fun wrappingKey(): SecretKey {
    val s = KeyStore.getInstance(STORE)
    s.load(null)
    (s.getKey(ALIAS, null) as? SecretKey)?.let { return it }
    val use = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
    val p = KeyGenParameterSpec.Builder(ALIAS, use)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setKeySize(256)
      .build()
    val g = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE)
    g.init(p)
    return g.generateKey()
  }

  fun write(name: String, value: String) {
    val c = Cipher.getInstance(CIPHER)
    c.init(Cipher.ENCRYPT_MODE, wrappingKey())
    c.updateAAD(name.toByteArray())
    val b = c.iv + c.doFinal(value.toByteArray())
    check(kept.edit().putString(name, Base64.encodeToString(b, Base64.NO_WRAP)).commit())
  }

  fun read(name: String): String {
    val b = Base64.decode(kept.getString(name, null) ?: return "", Base64.NO_WRAP)
    val c = Cipher.getInstance(CIPHER)
    c.init(Cipher.DECRYPT_MODE, wrappingKey(), GCMParameterSpec(TAG_BITS, b, 0, IV_BYTES))
    c.updateAAD(name.toByteArray())
    return String(c.doFinal(b, IV_BYTES, b.size - IV_BYTES))
  }

  fun delete(name: String) {
    check(kept.edit().remove(name).commit())
  }
}
