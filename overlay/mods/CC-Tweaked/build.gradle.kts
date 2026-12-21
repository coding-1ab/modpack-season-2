plugins {
    `java-library`
    id("net.neoforged.moddev")
}

apply(from = rootProject.file("gradle/mod.gradle"))

sourceSets.main {
    for (part in listOf("core-api", "common-api", "forge-api", "core", "common", "forge")) {
        for (kind in listOf("main", "client")) {
            val src = rootProject.file("mods/CC-Tweaked/projects/$part/src/$kind")
            java.srcDir(src.resolve("java"))
            resources.srcDir(src.resolve("resources"))
        }
    }
    resources.srcDir("projects/common/src/generated/resources")
}

dependencies {
    compileOnly("org.checkerframework:checker-qual:3.49.1")
    compileOnly("com.google.auto.service:auto-service-annotations:1.1.1")
    annotationProcessor("com.google.auto.service:auto-service:1.1.1")

    jarJar(implementation("cc.tweaked:cobalt:0.9.9")!!)
    jarJar(implementation("com.jcraft:jzlib:1.1.3")!!)
    implementation("io.netty:netty-handler-proxy:4.1.97.Final")
    compileOnly(project(":Create"))
    compileOnly("net.commoble.morered:morered-1.21.1:6.0.0.3") { isTransitive = false }
    compileOnly("dev.emi:emi-neoforge:1.1.22+1.21.1") { isTransitive = false }
    compileOnly("maven.modrinth:iris:1.8.12+1.21.1-neoforge") { isTransitive = false }
    compileOnly("mezz.jei:jei-1.21.1-neoforge:19.27.0.340") { isTransitive = false }
}
