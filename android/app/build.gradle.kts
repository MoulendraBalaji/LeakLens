import java.io.File

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val repoRoot = rootDir.parentFile
val keystorePath = System.getenv("ANDROID_KEYSTORE_PATH")
val keystorePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
val keyAliasEnv = System.getenv("ANDROID_KEY_ALIAS")
val keyPasswordEnv = System.getenv("ANDROID_KEY_PASSWORD")
val hasReleaseSigning = !keystorePath.isNullOrBlank() &&
    File(keystorePath).exists() &&
    !keystorePassword.isNullOrBlank() &&
    !keyAliasEnv.isNullOrBlank() &&
    !keyPasswordEnv.isNullOrBlank()

android {
    namespace = "com.leaklens.app"
    compileSdk = 35
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "com.leaklens.app"
        minSdk = 26
        targetSdk = 35
        versionCode = (System.getenv("LEAKLENS_VERSION_CODE") ?: "11").toInt()
        versionName = System.getenv("LEAKLENS_VERSION_NAME") ?: "0.1.0-beta.11"

        externalNativeBuild {
            cmake {
                arguments += listOf("-DANDROID_STL=none")
            }
        }
    }

    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "armeabi-v7a", "x86_64")
            isUniversalApk = true
        }
    }

    packaging {
        jniLibs {
            // Keep uncompressed for Android 15+ 16 KB page alignment & direct mmap (lower RAM).
            useLegacyPackaging = false
        }
    }

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = File(keystorePath!!)
                storePassword = keystorePassword
                keyAlias = keyAliasEnv
                keyPassword = keyPasswordEnv
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            signingConfig = if (hasReleaseSigning) {
                signingConfigs.getByName("release")
            } else {
                signingConfigs.getByName("debug")
            }
        }
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
            version = "3.22.1"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets["main"].assets.srcDir(layout.buildDirectory.dir("generated/leaklensAssets"))
    sourceSets["main"].res.srcDir(layout.buildDirectory.dir("generated/leaklensRes"))
}

// Copy single-source-of-truth CSS, audited local JS runtime, OFL variable fonts,
// and SQUINT icons from repo root (zero duplicate binaries committed under android/).
val syncAssets = tasks.register("syncLeakLensAssets") {
    val outAssets = layout.buildDirectory.dir("generated/leaklensAssets")
    val outRes = layout.buildDirectory.dir("generated/leaklensRes")
    inputs.dir(File(repoRoot, "assets/styles"))
    inputs.dir(File(repoRoot, "assets/js"))
    inputs.dir(File(repoRoot, "assets/fonts/squint"))
    inputs.dir(File(repoRoot, "assets/brand/rendered/android"))
    outputs.dirs(outAssets, outRes)

    doLast {
        val assetRoot = outAssets.get().asFile
        val resRoot = outRes.get().asFile
        assetRoot.deleteRecursively()
        resRoot.deleteRecursively()

        val cssDir = File(assetRoot, "styles").apply { mkdirs() }
        File(repoRoot, "assets/styles/squint.css").copyTo(File(cssDir, "squint.css"), overwrite = true)

        val jsFile = File(repoRoot, "assets/js/app.js")
        if (jsFile.exists()) {
            val jsDir = File(assetRoot, "js").apply { mkdirs() }
            jsFile.copyTo(File(jsDir, "app.js"), overwrite = true)
        }

        val fontsDir = File(assetRoot, "fonts/squint").apply { mkdirs() }
        File(repoRoot, "assets/fonts/squint").listFiles()?.filter { it.extension == "ttf" }?.forEach {
            it.copyTo(File(fontsDir, it.name), overwrite = true)
        }

        val srcIcons = File(repoRoot, "assets/brand/rendered/android")
        mapOf(
            "mipmap-mdpi" to "ic_launcher_mdpi.png",
            "mipmap-hdpi" to "ic_launcher_hdpi.png",
            "mipmap-xhdpi" to "ic_launcher_xhdpi.png",
            "mipmap-xxhdpi" to "ic_launcher_xxhdpi.png",
            "mipmap-xxxhdpi" to "ic_launcher_xxxhdpi.png",
        ).forEach { (dir, file) ->
            val target = File(resRoot, dir).apply { mkdirs() }
            File(srcIcons, file).copyTo(File(target, "ic_launcher.png"), overwrite = true)
        }
        val anydpi = File(resRoot, "mipmap-anydpi-v26").apply { mkdirs() }
        File(anydpi, "ic_launcher.xml").writeText(
            """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/squint_flare" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />
</adaptive-icon>
"""
        )
        val drawable = File(resRoot, "drawable").apply { mkdirs() }
        File(srcIcons, "ic_launcher_foreground.png").copyTo(File(drawable, "ic_launcher_foreground.png"), overwrite = true)
        File(srcIcons, "ic_launcher_monochrome.png").copyTo(File(drawable, "ic_launcher_monochrome.png"), overwrite = true)
        val values = File(resRoot, "values").apply { mkdirs() }
        File(values, "colors.xml").writeText(
            """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="squint_flare">#FF4B1F</color>
    <color name="squint_night">#0E0E0D</color>
</resources>
"""
        )
    }
}

tasks.named("preBuild") {
    dependsOn(syncAssets)
}

dependencies {
    // Minimal AndroidX strictly for Activity Result APIs and WindowInsets/edge-to-edge.
    // Zero networking permissions, zero Play Services, zero CameraX, zero ML Kit AARs.
    implementation("androidx.activity:activity:1.9.3")
    implementation("androidx.core:core:1.15.0")
}
