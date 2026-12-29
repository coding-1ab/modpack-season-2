pluginManagement {
    plugins {
        // Keep NeoGradle's DiffPatch dependencies off CC: Tweaked's plugin classpath.
        id("net.neoforged.gradle.userdev") version "7.1.39"
    }
    includeBuild("build-logic")
    includeBuild("mods/Simulated-Project/buildSrc") { name = "simulated-build-logic" }
    includeBuild("mods/Veil/buildSrc") { name = "veil-build-logic" }
    includeBuild("mods/CC-Tweaked/build-logic") { name = "cc-build-logic" }
    includeBuild("mods/NaturesSpirit/buildSrc") { name = "natures-spirit-build-logic" }
    repositories {
        mavenCentral()
        gradlePluginPortal()
        maven("https://maven.architectury.dev/")
        maven("https://maven.neoforged.net/releases")

        maven("https://maven.fabricmc.net/") {
            content { includeGroupByRegex("net[.]fabricmc([.].*)?"); includeGroup("fabric-loom") }
        }
        maven("https://maven.squiddev.cc") {
            content { includeGroup("cc.tweaked.vanilla-extract") }
        }
        maven { url = uri("https://maven.muon.rip/releases") }
    }
}

plugins {
    id("dev.codinglabs.gradle.add-mod")
    id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}
rootProject.name = "codinglab-modpack-1.21.1"

include("updater")
include(":ae2")
project(":ae2").projectDir = file("mods/Applied-Energistics-2")

include(":sable")
project(":sable").projectDir = file("mods/sable")
for (part in listOf("common", "neoforge", "sable_rapier")) {
    include(":sable:$part")
    project(":sable:$part").projectDir = file("mods/sable/$part")
}

include(":Veil")
project(":Veil").projectDir = file("mods/Veil")
for (part in listOf("common", "neoforge")) {
    include(":Veil:$part")
    project(":Veil:$part").projectDir = file("mods/Veil/$part")
}

val modDirectories = mapOf(
    "AppleSkin" to "AppleSkin",
    "Climbable-Ropes" to "Climbable-Ropes",
    "Create" to "Create",
    "Create-Bits-n-Bobs" to "Create-Bits-n-Bobs",
    "Create-Stock-Bridge" to "Create-Stock-Bridge/NeoForge",
    "CreateBigCannons" to "CreateBigCannons",
    "CreateCentralKitchen" to "CreateCentralKitchen",
    "CreateDragonPlus" to "CreateDragonPlus",
    "CreateEnchantmentIndustry" to "CreateEnchantmentIndustry",
    "FarmersDelight" to "FarmersDelight",
    "FunctionalStorage" to "FunctionalStorage",
    "NaturesSpirit" to "NaturesSpirit",
    "Neo-Language-Reload" to "Neo-Language-Reload",
    "Quicksand" to "Quicksand",
    "Spice-of-Life-Carrot-Edition" to "Spice-of-Life-Carrot-Edition",
    "create-new-age" to "create-new-age",
    "create-propulsion-simulated" to "create-propulsion-simulated",
    "create_connected" to "create_connected",
    "create_power_loader" to "create_power_loader",
    "createaddition" to "createaddition",
    "ironchest" to "ironchest",
    "ironshulkerboxes" to "ironshulkerboxes",
    "iteminteractions" to "iteminteractions",
    "sable-companion" to "sable-companion",
    "simulated" to "Simulated-Project/simulated",
    "offroad" to "Simulated-Project/offroad",
    "aeronautics" to "Simulated-Project/aeronautics",

)
for ((name, directory) in modDirectories) {
    include(":$name")
    project(":$name").projectDir = file("mods/$directory")
    if (directory.startsWith("Simulated-Project/")) {
        include(":$name:common", ":$name:neoforge")
    }
    if (name == "NaturesSpirit") {
        include(":$name:common", ":$name:neoforge")
        project(":$name:common").projectDir = file("mods/$directory/common")
        project(":$name:neoforge").projectDir = file("mods/$directory/neoforge")
    }
    if (name == "create-new-age") {
        include(":$name:common", ":$name:neoforge")
        project(":$name:common").projectDir = file("mods/$directory/common")
        project(":$name:neoforge").projectDir = file("mods/$directory/neoforge")
    }
}

val ccDir = file("mods/CC-Tweaked")
include(":cc-tweaked")
project(":cc-tweaked").projectDir = ccDir
val ccModules = listOf("core-api", "core", "common-api", "common", "forge-api", "forge", "lints", "standalone")
for (module in ccModules) {
    include(":cc-tweaked:$module")
    project(":cc-tweaked:$module").projectDir = ccDir.resolve("projects/$module")
}

// CC's convention plugins and modules use the upstream version catalog.
dependencyResolutionManagement.versionCatalogs.create("libs") {
    from(files(ccDir.resolve("gradle/libs.versions.toml")))
    // ModDev requires CC's game-test classpath to match the runtime Kotlin stdlib.
    version("kotlin", providers.gradleProperty("kotlin_version").get())
    version("neoForge", providers.gradleProperty("neo_version").get())
    version("parchment", providers.gradleProperty("parchment_mappings_version").get())
    version("parchmentMc", providers.gradleProperty("parchment_minecraft_version").get())
}
