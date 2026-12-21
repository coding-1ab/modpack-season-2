plugins {
    `java-library`
    id("net.neoforged.moddev")
}

apply(from = rootProject.file("gradle/mod.gradle"))

sourceSets.main {
    for (part in listOf("core-api", "common-api", "forge-api")) {
        for (kind in listOf("main", "client")) {
            val src = rootProject.file("mods/CC-Tweaked/projects/$part/src/$kind")
            java.srcDir(src.resolve("java"))
            resources.srcDir(src.resolve("resources"))
        }
    }
}

dependencies {
    compileOnly("org.checkerframework:checker-qual:3.49.1")
    compileOnly("com.google.auto.service:auto-service-annotations:1.1.1")
    annotationProcessor("com.google.auto.service:auto-service:1.1.1")
}
