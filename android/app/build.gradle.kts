plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "io.github.rollk2.pocketmonocard"
    compileSdk = 37

    defaultConfig {
        applicationId = "io.github.rollk2.pocketmonocard"
        minSdk = 31
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += "arm64-v8a" }
    }

    buildFeatures { compose = true }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // The engine's Kotlin, which UniFFI writes from the library
    // (scripts/android.sh).
    sourceSets.getByName("main").kotlin.srcDir("src/main/uniffi")
}

dependencies {
    val compose = platform("androidx.compose:compose-bom:2026.09.00")
    implementation(compose)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.11.1")
    // UniFFI's Kotlin calls the library through JNA.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
}
