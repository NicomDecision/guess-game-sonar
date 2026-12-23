plugins {
  id("com.android.application")
}

val releaseKeystoreFile = providers.environmentVariable("ANDROID_KEYSTORE_FILE").orNull
val releaseKeystorePassword = providers.environmentVariable("ANDROID_KEYSTORE_PASSWORD").orNull
val releaseKeyAlias = providers.environmentVariable("ANDROID_KEY_ALIAS").orNull
val releaseKeyPassword = providers.environmentVariable("ANDROID_KEY_PASSWORD").orNull

// ABIs to package. Defaults to the release ABI; pass -Pabi=x86_64 to build an
// emulator/Waydroid APK instead.
val abis = (providers.gradleProperty("abi").orNull?.takeIf { it.isNotBlank() } ?: "arm64-v8a")
  .split(',')
  .map { it.trim() }
  .filter { it.isNotEmpty() }

android {
  namespace = "ua.com.nicom.skyshield"
  compileSdk = 36
  // Must match the NDK installed by .github/actions/build-android and used by
  // cargo-ndk. Otherwise AGP uses its own default NDK version, which the CI
  // runner lacks, and silently skips stripping, dropping the AAB debug symbols.
  ndkVersion = "27.3.13750724"

  compileOptions {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
  }

  defaultConfig {
    applicationId = "ua.com.nicom.skyshield"
    minSdk = 26
    targetSdk = 36
    versionCode = providers.environmentVariable("ANDROID_VERSION_CODE").orNull?.toIntOrNull() ?: 1
    versionName = providers.environmentVariable("APP_VERSION").orNull?.takeIf { it.isNotBlank() } ?: "0.0.0"
    ndk {
      abiFilters += abis
    }
    manifestPlaceholders["nativeLibraryName"] = "skyshield_game"
  }

  signingConfigs {
    if (releaseKeystoreFile != null) {
      create("release") {
        storeFile = file(releaseKeystoreFile)
        storePassword = releaseKeystorePassword
          ?: error("ANDROID_KEYSTORE_PASSWORD must be set when ANDROID_KEYSTORE_FILE is set")
        keyAlias = releaseKeyAlias
          ?: error("ANDROID_KEY_ALIAS must be set when ANDROID_KEYSTORE_FILE is set")
        keyPassword = releaseKeyPassword
          ?: error("ANDROID_KEY_PASSWORD must be set when ANDROID_KEYSTORE_FILE is set")
      }
    }
  }

  buildTypes {
    getByName("release") {
      // Use the upload keystore in CI; keep debug signing for local builds
      // where no upload keystore has been configured.
      signingConfig = if (releaseKeystoreFile != null) {
        signingConfigs.getByName("release")
      } else {
        signingConfigs.getByName("debug")
      }
      // Requires a Rust build with symbols (Cargo profile "android-release").
      // AGP strips the packaged .so and puts symbols in the AAB metadata for Play.
      ndk {
        debugSymbolLevel = "FULL"
      }
    }
  }

  packaging {
    jniLibs {
      excludes += "**/libgpui_mobile.so"
      // Store the native library compressed; it shrinks the APK by ~14 MB.
      useLegacyPackaging = true
    }
  }

  dependencies {
    testImplementation("junit:junit:4.13.2")
  }
}
