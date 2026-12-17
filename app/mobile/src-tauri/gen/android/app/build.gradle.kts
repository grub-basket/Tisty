import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

// The release workflow hands the upload key through these; without all four the release stays unsigned.
val uploadKey: Map<String, String>? = listOf(
    "TISTY_UPLOAD_KEYSTORE", "TISTY_UPLOAD_STORE_PASSWORD", "TISTY_UPLOAD_KEY_ALIAS", "TISTY_UPLOAD_KEY_PASSWORD"
).associateWith { System.getenv(it).orEmpty() }.takeIf { key -> key.values.all { it.isNotEmpty() } }

android {
    compileSdk = 37
    signingConfigs {
        uploadKey?.let { key ->
            create("upload") {
                storeFile = file(key.getValue("TISTY_UPLOAD_KEYSTORE"))
                storePassword = key.getValue("TISTY_UPLOAD_STORE_PASSWORD")
                keyAlias = key.getValue("TISTY_UPLOAD_KEY_ALIAS")
                keyPassword = key.getValue("TISTY_UPLOAD_KEY_PASSWORD")
            }
        }
    }
    namespace = "dev.rgdevment.tisty"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "dev.rgdevment.tisty"
        minSdk = 28
        targetSdk = 37
        // The release workflow names both outright: the CLI's tauri.properties came out at 1 and 1.0.
        versionCode = (System.getenv("TISTY_VERSION_CODE") ?: tauriProperties.getProperty("tauri.android.versionCode", "1")).toInt()
        versionName = System.getenv("TISTY_VERSION_NAME") ?: tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            uploadKey?.let { signingConfig = signingConfigs.getByName("upload") }
            ndk {
                abiFilters += listOf("arm64-v8a")
            }
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

// The TLS verifier's Kotlin half, at the version the Cargo lockfile pins for its Rust half.
val rustlsAndroid: String = Regex("name = \"rustls-platform-verifier-android\"\\r?\\nversion = \"([^\"]+)\"")
    .find(rootProject.file("../../../../../Cargo.lock").readText())
    ?.groupValues?.get(1)
    ?: error("Cargo.lock does not pin rustls-platform-verifier-android")

repositories {
    maven {
        url = uri("https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/")
    }
}

dependencies {
    implementation("org.rustls:rustls-platform-verifier:$rustlsAndroid")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("androidx.browser:browser:1.8.0")
    implementation("com.google.android.gms:play-services-auth:21.4.0")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = file("tauri.build.gradle.kts"))
