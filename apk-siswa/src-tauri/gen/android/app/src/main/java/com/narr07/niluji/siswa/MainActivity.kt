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
 * - Saat portal ujian dari server terbuka: aplikasi meminta disematkan (screen pinning),
 *   bilah sistem disembunyikan, layar terbagi diblokir, dan tombol kembali meminta konfirmasi.
 *   Opsi pengembang atau USB debugging yang menyala memblokir ujian sampai dimatikan.
 * - Ujian contoh (halaman /contoh milik aplikasi) berjalan dengan mode yang sama, kecuali blokir
 *   opsi pengembang, supaya siapa pun bisa mencoba aplikasi tanpa server sekolah.
 * - Di luar ujian, tombol kembali lebih dulu ditawarkan ke halaman (misalnya untuk membatalkan
 *   pemindaian QR). Bila halaman tidak memakainya, aplikasi ditutup seperti biasa.
 *
 * Penyematan memakai fitur bawaan Android. Pada HP biasa Android menampilkan konfirmasi,
 * dan siswa yang menolak tetap bisa mengerjakan ujian tanpa disematkan.
 */
class MainActivity : TauriActivity() {
  private var webView: WebView? = null
  private var exam: Ujian? = null
  private val inExam get() = exam != null
  private var blocker: AlertDialog? = null
  private var blockerReason: Blokir? = null
  private val handler = Handler(Looper.getMainLooper())

  private enum class Blokir { PENGEMBANG, LAYAR_TERBAGI }
  private enum class Ujian { SERVER, CONTOH }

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
        return
      }
      val view = webView
      if (view == null) {
        closeScreen()
        return
      }
      // Halaman menjawab "true" bila tombol kembali sudah dipakainya sendiri.
      view.evaluateJavascript("(function(){try{return !!(window.__nilujiKembali && window.__nilujiKembali());}catch(e){return false;}})()") { handled ->
        if (handled != "true" && !isFinishing) closeScreen()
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

  private fun closeScreen() {
    backCallback.isEnabled = false
    onBackPressedDispatcher.onBackPressed()
    backCallback.isEnabled = true
  }

  /**
   * Portal ujian adalah halaman http dari server, bukan halaman bawaan aplikasi.
   * Ujian contoh adalah halaman /contoh milik aplikasi sendiri.
   */
  private fun examOf(url: String?): Ujian? {
    if (url.isNullOrBlank()) return null
    val uri = Uri.parse(url)
    val host = uri.host ?: return null
    if (host.equals(APP_HOST, ignoreCase = true)) {
      return if ((uri.path ?: "").startsWith("/contoh")) Ujian.CONTOH else null
    }
    return if (uri.scheme == "http" && host != "localhost") Ujian.SERVER else null
  }

  private fun syncExamMode() {
    val now = examOf(webView?.url)
    if (now == exam) return
    val wasInExam = inExam
    exam = now
    if (inExam == wasInExam) return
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
    exam == Ujian.SERVER && developerOptionsOn() -> Blokir.PENGEMBANG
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
          "Opsi pengembang atau USB debugging di HP ini sedang menyala. Selama menyala, ujian tidak bisa dikerjakan.\n\n" +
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
    // Saat kembali ke aplikasi, mode ujian dipasang lagi pada pengecekan berikutnya.
    exam = null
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
    val contoh = exam == Ujian.CONTOH
    AlertDialog.Builder(this)
      .setTitle(if (contoh) "Keluar dari ujian contoh?" else "Keluar dari ujian?")
      .setMessage(
        if (contoh) "Jawaban ujian contoh tidak disimpan." else
          "Jawaban yang sudah tersimpan tetap aman di server. Anda bisa masuk lagi dengan alamat dan token yang sama selama waktu ujian masih ada."
      )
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
