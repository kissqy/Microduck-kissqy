import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.Properties
import java.util.TimeZone

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// 发布签名：key 和口令不进仓库。缺 keystore.properties 时 release 走未签名产物，
// 调试构建完全不受影响。
val keystoreProps: Properties? = rootProject.file("keystore.properties")
    .takeIf { it.exists() }
    ?.let { file -> Properties().apply { file.inputStream().use { load(it) } } }

// App 版本号：只改这里。规则见工作区 `.trae/rules/project_rules.md`「duckphone-ble 版本号」。
val appVersionName = "0.3.0"
val versionAssetsDir = layout.buildDirectory.dir("generated/versionAssets")

android {
    namespace = "com.microduck.phone"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.microduck.phone"
        minSdk = 26
        targetSdk = 35
        versionCode = 4
        versionName = appVersionName
    }

    signingConfigs {
        if (keystoreProps != null) {
            create("release") {
                storeFile = rootProject.file(keystoreProps.getProperty("storeFile"))
                storePassword = keystoreProps.getProperty("storePassword")
                keyAlias = keystoreProps.getProperty("keyAlias")
                keyPassword = keystoreProps.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = keystoreProps?.let { signingConfigs.getByName("release") }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    // 页面是 firmware/duckphone/static 的单向副本，由 tools/sync-web.sh 同步。
    // ble-bridge.js 放在 assets/ 根上，不在 duckphone/ 里，所以同步的 --delete 不会删它。
    // versionAssetsDir 里是构建时生成的 version.js（版本号 + 本次打包时间）。
    sourceSets["main"].assets.srcDirs(
        "src/main/assets",
        rootProject.file("../assets"),
        versionAssetsDir.get().asFile,
    )
}

// 每次构建都刷新打包时间；不能手写，否则 App 里显示的会是旧时间。
val generateVersionJs = tasks.register("generateVersionJs") {
    outputs.upToDateWhen { false }
    doLast {
        val dir = versionAssetsDir.get().asFile
        dir.mkdirs()
        val builtAt = SimpleDateFormat("yyyy-MM-dd HH:mm", Locale.CHINA)
            .apply { timeZone = TimeZone.getTimeZone("Asia/Shanghai") }
            .format(Date())
        dir.resolve("version.js").writeText(
            "window.DUCK_APP_INFO={version:\"$appVersionName\",builtAt:\"$builtAt\"};\n" +
                "(function(){var e=document.getElementById('appVersion');" +
                "if(e)e.textContent='v'+window.DUCK_APP_INFO.version+' · '+" +
                "window.DUCK_APP_INFO.builtAt;})();\n",
        )
    }
}
tasks.named("preBuild").configure { dependsOn(generateVersionJs) }

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.webkit:webkit:1.12.1")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}
