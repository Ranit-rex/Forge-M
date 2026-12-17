import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

val auraVersionProperties = Properties().apply {
    rootProject.file("version.properties").inputStream().use { load(it) }
}
val auraBuildNumber = providers.gradleProperty("auraBuildNumber")
    .orElse(auraVersionProperties.getProperty("VERSION_CODE", "1")).get().toInt()
val auraVersionName = providers.gradleProperty("auraVersionName")
    .orElse(auraVersionProperties.getProperty("VERSION_NAME", "1.0.0")).get()

val playStoreKeystore = providers.gradleProperty("playStoreKeystore").orNull
val playStoreStorePassword = providers.gradleProperty("playStoreStorePassword").orNull
val playStoreKeyAlias = providers.gradleProperty("playStoreKeyAlias").orNull
val playStoreKeyPassword = providers.gradleProperty("playStoreKeyPassword").orNull

android {
    namespace = "com.forgem.ai"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }

    defaultConfig {
        applicationId = "com.forgem.ai"
        minSdk = 26
        targetSdk = 37
        versionCode = auraBuildNumber
        versionName = auraVersionName
    }

    if (playStoreKeystore != null) {
        require(playStoreStorePassword != null && playStoreKeyAlias != null && playStoreKeyPassword != null) {
            "All Play upload signing properties must be supplied together"
        }
        signingConfigs {
            create("playStore") {
                storeFile = file(playStoreKeystore)
                storeType = "JKS"
                storePassword = playStoreStorePassword
                keyAlias = playStoreKeyAlias
                keyPassword = playStoreKeyPassword
            }
        }
    }

    buildTypes {
        getByName("release") {
            if (playStoreKeystore != null) signingConfig = signingConfigs.getByName("playStore")
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":shared"))
    implementation("androidx.activity:activity-compose:1.12.0")
    implementation("androidx.compose.runtime:runtime:1.13.0")
    implementation("androidx.compose.ui:ui:1.13.0")
}
