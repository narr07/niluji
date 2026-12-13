# Add project specific ProGuard rules here.
# You can control the set of applied configuration files using the
# proguardFiles setting in build.gradle.
#
# For more details, see
#   http://developer.android.com/guide/developing/tools/proguard.html

# If your project uses WebView with JS, uncomment the following
# and specify the fully qualified class name to the JavaScript interface
# class:
#-keepclassmembers class fqcn.of.javascript.interface.for.webview {
#   public *;
#}

# Uncomment this to preserve the line number information for
# debugging stack traces.
#-keepattributes SourceFile,LineNumberTable

# If you keep the line number information, uncomment this to
# hide the original source file name.
#-renamesourcefileattribute SourceFile

# --- NILUJI Siswa ---
# ML Kit (pemindai QR) mendaftarkan komponennya lewat refleksi: nama kelas registrar dibaca dari
# manifest lalu dibuat dengan konstruktor tanpa argumen. Tanpa aturan ini R8 membuang/mengganti
# kelasnya, ML Kit tidak terinisialisasi, dan aplikasi crash (NullPointerException di
# InputImage.fromMediaImage) begitu kamera memindai di build rilis.
-keep class com.google.firebase.components.ComponentRegistrar
-keep class * implements com.google.firebase.components.ComponentRegistrar {
  public <init>();
}
-keep class com.google.mlkit.common.internal.** { *; }
-keep class com.google.mlkit.common.sdkinternal.** { *; }
-keep class com.google.mlkit.vision.barcode.internal.** { *; }
-keep class com.google.mlkit.vision.common.internal.** { *; }
-keepattributes SourceFile,LineNumberTable
