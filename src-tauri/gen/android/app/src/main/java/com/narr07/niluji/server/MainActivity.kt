package com.narr07.niluji.server

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/**
 * NILUJI Server untuk Android (IFP dan HP guru).
 *
 * - Server ujian dijaga oleh [NilujiServerService] (layanan latar depan) sejak aplikasi dibuka.
 * - Tombol Kembali: kembali satu halaman di aplikasi; di halaman pertama aplikasi hanya
 *   dipindah ke latar, tidak ditutup, supaya server ujian tetap berjalan. Server dimatikan
 *   lewat tombol "Matikan server" di aplikasi.
 */
class MainActivity : TauriActivity() {
  private var webView: WebView? = null

  // Tombol kembali diatur sendiri, bukan diteruskan langsung ke riwayat WebView.
  override val handleBackNavigation: Boolean = false

  private val backCallback = object : OnBackPressedCallback(true) {
    override fun handleOnBackPressed() {
      val wv = webView
      if (wv != null && wv.canGoBack()) {
        wv.goBack()
      } else {
        moveTaskToBack(true)
      }
    }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    onBackPressedDispatcher.addCallback(this, backCallback)
    jagaJarakTepiLayar(findViewById(android.R.id.content))
    mintaIzinNotifikasi()
    NilujiServerService.mulai(this)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    this.webView = webView
  }

  // Tampilan digambar sampai tepi layar (edge-to-edge), jadi isi aplikasi diberi jarak sebesar
  // status bar, bilah navigasi, potongan kamera, dan keyboard layar. Tanpa ini navbar tertutup
  // jam/sinyal, dan isian di bagian bawah tertutup keyboard.
  private fun jagaJarakTepiLayar(isi: View) {
    ViewCompat.setOnApplyWindowInsetsListener(isi) { v, insets ->
      val bar = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val keyboard = insets.getInsets(WindowInsetsCompat.Type.ime())
      v.setPadding(bar.left, bar.top, bar.right, maxOf(bar.bottom, keyboard.bottom))
      WindowInsetsCompat.CONSUMED
    }
  }

  // Android 13+: tanpa izin ini notifikasi "Server ujian aktif" tidak tampil, tetapi layanan dan
  // server tetap berjalan. Jadi cukup diminta sekali; bila ditolak, aplikasi tetap bisa dipakai.
  private fun mintaIzinNotifikasi() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
      ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
    ) {
      requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
    }
  }
}
