plugins {
    id("com.android.application")
}

android {
    namespace = "com.ayubjonyakubov1.usercards"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.ayubjonyakubov1.usercards"
        minSdk = 23
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.games:games-activity:4.4.0")
}
