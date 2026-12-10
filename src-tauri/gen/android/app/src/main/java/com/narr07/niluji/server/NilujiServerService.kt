package com.narr07.niluji.server

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

/**
 * Menjaga server ujian NILUJI tetap hidup.
 *
 * Server ujian (Rust/axum) berjalan di proses aplikasi ini. Tanpa layanan latar depan, Android
 * menghentikan proses itu begitu layar mati atau guru membuka aplikasi lain, dan semua siswa
 * kehilangan sambungan. Layanan ini:
 * - menahan proses di prioritas latar depan, dengan notifikasi tetap "Server ujian aktif";
 * - menahan CPU (PARTIAL_WAKE_LOCK) dan WiFi (WifiLock kinerja tinggi) supaya tidak tidur saat
 *   layar mati.
 *
 * Layanan berhenti bersama prosesnya (tombol "Matikan server" di aplikasi), dan tidak dihidupkan
 * ulang otomatis oleh sistem (START_NOT_STICKY): server hanya berjalan bila guru membuka aplikasinya.
 */
class NilujiServerService : Service() {
  private var wakeLock: PowerManager.WakeLock? = null
  private var wifiLock: WifiManager.WifiLock? = null

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    buatSaluran()
    val tipe = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
    } else {
      0
    }
    ServiceCompat.startForeground(this, ID_NOTIFIKASI, notifikasi(), tipe)
    tahanKunci()
    return START_NOT_STICKY
  }

  override fun onDestroy() {
    lepasKunci()
    super.onDestroy()
  }

  private fun buatSaluran() {
    val manager = getSystemService(NotificationManager::class.java)
    val saluran = NotificationChannel(SALURAN, "Server ujian", NotificationManager.IMPORTANCE_LOW).apply {
      description = "Tanda bahwa server ujian NILUJI sedang berjalan"
      setShowBadge(false)
    }
    manager.createNotificationChannel(saluran)
  }

  private fun notifikasi(): Notification {
    val buka = PendingIntent.getActivity(
      this,
      0,
      Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
      PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
    )
    return NotificationCompat.Builder(this, SALURAN)
      .setSmallIcon(R.drawable.ic_niluji_monokrom)
      .setContentTitle("Server ujian NILUJI aktif")
      .setContentText("Siswa bisa masuk ujian selama aplikasi ini berjalan. Ketuk untuk membuka.")
      .setOngoing(true)
      .setOnlyAlertOnce(true)
      .setCategory(NotificationCompat.CATEGORY_SERVICE)
      .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
      .setContentIntent(buka)
      .build()
  }

  private fun tahanKunci() {
    if (wakeLock == null) {
      val power = getSystemService(Context.POWER_SERVICE) as PowerManager
      wakeLock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "NILUJI::ServerUjian").apply {
        setReferenceCounted(false)
        acquire()
      }
    }
    if (wifiLock == null) {
      val wifi = applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
      @Suppress("DEPRECATION")
      val mode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
        WifiManager.WIFI_MODE_FULL_LOW_LATENCY
      } else {
        WifiManager.WIFI_MODE_FULL_HIGH_PERF
      }
      wifiLock = wifi.createWifiLock(mode, "NILUJI::ServerUjian").apply {
        setReferenceCounted(false)
        acquire()
      }
    }
  }

  private fun lepasKunci() {
    wakeLock?.let { if (it.isHeld) it.release() }
    wakeLock = null
    wifiLock?.let { if (it.isHeld) it.release() }
    wifiLock = null
  }

  companion object {
    private const val SALURAN = "server_ujian"
    private const val ID_NOTIFIKASI = 1

    fun mulai(context: Context) {
      ContextCompat.startForegroundService(context, Intent(context, NilujiServerService::class.java))
    }
  }
}
