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
        versionCode = 12
        versionName = "0.4.8"
        ndk { abiFilters += "arm64-v8a" }
    }

    // The release key, kept out of the repository: its file and password
    // are Gradle properties (~/.gradle/gradle.properties), §5020. A build
    // without them makes no signed release.
    val storeFile = providers.gradleProperty("POCKETMONOCARD_STORE_FILE").orNull
    val storePassword = providers.gradleProperty("POCKETMONOCARD_STORE_PASSWORD").orNull
    signingConfigs {
        if (storeFile != null && storePassword != null) {
            create("release") {
                this.storeFile = file(storeFile)
                this.storePassword = storePassword
                keyAlias = providers.gradleProperty("POCKETMONOCARD_KEY_ALIAS").orNull ?: "pocketmonocard"
                keyPassword = storePassword
            }
        }
    }

    buildTypes {
        // Beside the release, never over it: the debug build is another
        // app, with its own edits (§5020).
        getByName("debug") {
            applicationIdSuffix = ".debug"
            versionNameSuffix = "-debug"
        }
        getByName("release") {
            signingConfig = signingConfigs.findByName("release")
            // Not shrunk: UniFFI's Kotlin reaches the engine through
            // JNA, which finds its classes by reflection.
            isMinifyEnabled = false
        }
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
