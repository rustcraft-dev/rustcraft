# GameTextInput logs each text typed, passwords included: no debug line in a release build.
-assumenosideeffects class android.util.Log {
    public static int d(...);
    public static int v(...);
}

# The game's library calls the Java side by name (JNI): nothing of it is renamed or dropped.
-keep class dev.rustcraft.game.** { *; }
-keep class com.google.androidgamesdk.** { *; }
-keep class androidx.core.graphics.Insets { *; }
-keep class androidx.core.view.WindowInsetsCompat { *; }
-keep class androidx.core.view.WindowInsetsCompat$Type { *; }
-dontobfuscate
