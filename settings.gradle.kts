pluginManagement {
    includeBuild("build-logic")
    repositories {
        gradlePluginPortal()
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

val modDirectories = mapOf(
    "AppleSkin" to "AppleSkin",
    "CC-Tweaked" to "CC-Tweaked",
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
    "NatureSpiritForge" to "NatureSpiritForge",
    "Neo-Language-Reload" to "Neo-Language-Reload",
    "Quicksand" to "Quicksand",
    "Spice-of-Life-Carrot-Edition" to "Spice-of-Life-Carrot-Edition",
    "Veil" to "Veil",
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
    "cc-api" to "CC-Tweaked/projects/common-api",
)
for ((name, directory) in modDirectories) {
    include(":$name")
    project(":$name").projectDir = file("mods/$directory")
}
