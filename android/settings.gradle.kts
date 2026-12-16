// Pocket Monocard, the Android app over the Monocard engine (docs/notes, §5002).
// GPL-3.0-or-later.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "PocketMonocard"
include(":app")
