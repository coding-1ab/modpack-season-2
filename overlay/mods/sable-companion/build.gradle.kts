plugins {
    `java-library`
    id("net.neoforged.moddev")
}

apply(from = rootProject.file("gradle/mod.gradle"))

group = "dev.ryanhcode.sable-companion"
base.archivesName.set("sable-companion-common")
tasks.jar { from("LICENSE") }
