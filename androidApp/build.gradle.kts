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


    buildTypes {
        getByName("release") {
            signingConfig = signingConfigs.getByName("debug")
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
