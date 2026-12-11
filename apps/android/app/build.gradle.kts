plugins {
    id("com.android.application")
}

// Release signing comes from the environment, never from the repository:
// PITY_KEYSTORE (path), PITY_KEYSTORE_PASSWORD, PITY_KEY_ALIAS, PITY_KEY_PASSWORD.
// Without them the release APK is signed with the local debug key: installable
// for testing, but not for the Play Store.
val keystore = System.getenv("PITY_KEYSTORE")?.let { file(it) }?.takeIf { it.exists() }

android {
    namespace = "com.pitypleasure.app"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.pitypleasure.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }

    signingConfigs {
        if (keystore != null) {
            create("release") {
                storeFile = keystore
                storePassword = System.getenv("PITY_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("PITY_KEY_ALIAS")
                keyPassword = System.getenv("PITY_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = if (keystore != null) signingConfigs.getByName("release") else signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    lint {
        abortOnError = true
        warningsAsErrors = false
    }
}

// Rust engine + public blocklist, built before every build.
val prepareNative by tasks.registering(Exec::class) {
    workingDir = rootDir
    commandLine("sh", "prepare.sh")
}
tasks.named("preBuild") { dependsOn(prepareNative) }
