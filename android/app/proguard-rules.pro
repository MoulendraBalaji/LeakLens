# LeakLens R8 keep rules (verified against JNI + @JavascriptInterface bridge)
-keep class com.leaklens.app.MainActivity { *; }
-keep class com.leaklens.app.MainActivity$NativeBridge { *; }
-keep class com.leaklens.app.LiveCameraActivity { *; }
-keep class com.leaklens.app.LiveCameraActivity$Companion { *; }
-keepclassmembers class * {
    native <methods>;
}
-keepattributes *Annotation*,JavascriptInterface
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
