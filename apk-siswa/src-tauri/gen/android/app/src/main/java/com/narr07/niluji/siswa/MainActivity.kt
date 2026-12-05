package com.narr07.niluji.siswa

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AlertDialog
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

/**
 * Mode ujian NILUJI Siswa.
 *
 * - Tangkapan layar dan rekam layar diblokir (FLAG_SECURE) selama aplikasi terbuka. Pratinjau di
 *   daftar aplikasi terbaru juga ikut kosong.
 * - Layar tetap menyala.
 * - Jendela mengambang dari aplikasi lain (chat head, overlay) disembunyikan di Android 12+.
 * - Opsi pengembang atau USB debugging yang menyala memblokir aplikasi sampai dimatikan.
 * - Saat portal ujian dari server terbuka: aplikasi meminta disematkan (screen pinning),
 *   bilah sistem disembunyikan, layar terbagi diblokir, dan tombol kembali meminta konfirmasi.
 *
 * Penyematan memakai fitur bawaan Android. Pada HP biasa Android menampilkan konfirmasi,
 * dan siswa yang menolak tetap bisa mengerjakan ujian tanpa disematkan.
 */
class MainActivity : TauriActivity() {
  private var webView: WebView? = null
  private var inExam = false
  private var blocker: AlertDialog? = null
  private var blockerReason: Blokir? = null
  private val handler = Handler(Looper.getMainLooper())

  private enum class Blokir { PENGEMBANG, LAYAR_TERBAGI }

  // Tombol kembali diatur sendiri, bukan diteruskan ke riwayat WebView.
  override val handleBackNavigation: Boolean = false

  private val watchUrl = object : Runnable {
    override fun run() {
      syncExamMode()
      syncBlocker()
      handler.postDelayed(this, 700)
    }
  }

  private val backCallback = object : OnBackPressedCallback(true) {
    override fun handleOnBackPressed() {
      if (inExam) {
        confirmLeaveExam()
      } else {
        isEnabled = false
        onBackPressedDispatcher.onBackPressed()
        isEnabled = true
      }
    }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    window.addFlags(WindowManager.LayoutParams.FLAG_SECURE or WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
      // Butuh izin HIDE_OVERLAY_WINDOWS (izin normal, otomatis diberikan).
      window.setHideOverlayWindows(true)
    }
    onBackPressedDispatcher.addCallback(this, backCallback)
  }

  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
  }

  override fun onResume() {
    super.onResume()
    handler.post(watchUrl)
  }

  override fun onPause() {
    handler.removeCallbacks(watchUrl)
    super.onPause()
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus && inExam) hideSystemBars()
  }

  override fun onMultiWindowModeChanged(isInMultiWindowMode: Boolean, newConfig: android.content.res.Configuration) {
    super.onMultiWindowModeChanged(isInMultiWindowMode, newConfig)
    syncBlocker()
  }

  /** Portal ujian adalah halaman http dari server, bukan halaman bawaan aplikasi. */
  private fun isExamUrl(url: String?): Boolean {
    if (url.isNullOrBlank()) return false
    val uri = Uri.parse(url)
    val host = uri.host ?: return false
    return uri.scheme == "http" && !host.equals(APP_HOST, ignoreCase = true) && host != "localhost"
  }

  private fun syncExamMode() {
    val nowInExam = isExamUrl(webView?.url)
    if (nowInExam == inExam) return
    inExam = nowInExam
    if (inExam) {
      hideSystemBars()
      try {
        startLockTask()
      } catch (_: Exception) {
        // Penyematan tidak tersedia di perangkat ini. Ujian tetap bisa dikerjakan.
      }
    } else {
      leaveLockTask()
      showSystemBars()
    }
  }

  /** Opsi pengembang atau USB debugging menyala. Keduanya bisa dipakai untuk mengakali ujian. */
  private fun developerOptionsOn(): Boolean {
    val cr = contentResolver
    return try {
      Settings.Global.getInt(cr, Settings.Global.DEVELOPMENT_SETTINGS_ENABLED, 0) != 0 ||
        Settings.Global.getInt(cr, Settings.Global.ADB_ENABLED, 0) != 0
    } catch (_: Exception) {
      false
    }
  }

  private fun currentBlock(): Blokir? = when {
    developerOptionsOn() -> Blokir.PENGEMBANG
    inExam && isInMultiWindowMode -> Blokir.LAYAR_TERBAGI
    else -> null
  }

  /** Tampilkan atau tutup layar blokir sesuai keadaan sekarang. Dicek ulang setiap 700 ms. */
  private fun syncBlocker() {
    val reason = currentBlock()
    if (reason == blockerReason && (reason == null || blocker?.isShowing == true)) return
    blocker?.setOnDismissListener(null)
    blocker?.dismiss()
    blocker = null
    blockerReason = reason
    if (reason == null || isFinishing) return

    val builder = AlertDialog.Builder(this).setCancelable(false)
    when (reason) {
      Blokir.PENGEMBANG -> builder
        .setTitle("Matikan Opsi Pengembang")
        .setMessage(
          "Opsi pengembang atau USB debugging di HP ini sedang menyala. Selama menyala, NILUJI Siswa tidak bisa dipakai untuk ujian.\n\n" +
            "Buka Pengaturan, matikan sakelar Opsi pengembang (Developer options) di bagian paling atas, lalu kembali ke aplikasi ini."
        )
        .setPositiveButton("Buka Pengaturan") { _, _ -> openDeveloperSettings() }
      Blokir.LAYAR_TERBAGI -> builder
        .setTitle("Tutup layar terbagi")
        .setMessage("Ujian harus dikerjakan dengan NILUJI Siswa memenuhi layar. Tutup aplikasi lain di layar terbagi atau jendela mengambang, lalu lanjutkan.")
    }
    blocker = builder.create().also {
      // Ditutup tanpa memperbaiki keadaannya: munculkan lagi pada pengecekan berikutnya.
      it.setOnDismissListener { blockerReason = null }
      it.show()
    }
  }

  private fun openDeveloperSettings() {
    // Saat disematkan Android tidak mengizinkan membuka aplikasi lain, jadi lepas dulu.
    leaveLockTask()
    inExam = false
    val intents = listOf(
      Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS),
      Intent(Settings.ACTION_SETTINGS)
    )
    for (intent in intents) {
      try {
        startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        return
      } catch (_: ActivityNotFoundException) {
        // Coba halaman pengaturan berikutnya.
      }
    }
  }

  private fun confirmLeaveExam() {
    AlertDialog.Builder(this)
      .setTitle("Keluar dari ujian?")
      .setMessage("Jawaban yang sudah tersimpan tetap aman di server. Anda bisa masuk lagi dengan alamat dan token yang sama selama waktu ujian masih ada.")
      .setNegativeButton("Lanjutkan Ujian", null)
      .setPositiveButton("Keluar") { _, _ ->
        leaveLockTask()
        webView?.loadUrl(APP_HOME)
      }
      .show()
  }

  private fun leaveLockTask() {
    try {
      stopLockTask()
    } catch (_: Exception) {
      // Tidak sedang disematkan.
    }
  }

  private fun hideSystemBars() {
    val controller = WindowCompat.getInsetsController(window, window.decorView)
    controller.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    controller.hide(WindowInsetsCompat.Type.systemBars())
  }

  private fun showSystemBars() {
    WindowCompat.getInsetsController(window, window.decorView).show(WindowInsetsCompat.Type.systemBars())
  }

  companion object {
    private const val APP_HOST = "tauri.localhost"
    private const val APP_HOME = "http://tauri.localhost/"
  }
}
