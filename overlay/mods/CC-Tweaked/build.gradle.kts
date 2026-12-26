// SPDX-FileCopyrightText: 2022 The CC: Tweaked Developers
//
// SPDX-License-Identifier: MPL-2.0

import cc.tweaked.gradle.JUnitExt
import java.util.Properties
import org.gradle.plugins.ide.idea.model.IdeaModel
import org.gradle.api.tasks.SourceSetContainer
import org.gradle.api.tasks.compile.JavaCompile
import org.jetbrains.gradle.ext.*
import org.jetbrains.gradle.ext.Application

plugins {
    `java-library`
    id("cc-tweaked.base-convention")
}

// The upstream build uses these absolute Gradle paths. Keep the CC modules
// together without publishing their helper JARs as separate Minecraft mods.
val ccProperties = Properties()
file("gradle.properties").inputStream().use { ccProperties.load(it) }
version = ccProperties.getProperty("version")
val modules = file("projects")
configure(rootProject.subprojects.filter { it.projectDir.parentFile == modules }) {
    version = ccProperties.getProperty("version")
    extra["isUnstable"] = ccProperties.getProperty("isUnstable")
}

project(":forge") {
    configurations.configureEach {
        resolutionStrategy.dependencySubstitution {
            substitute(module("com.simibubi.create:create-1.21.1")).using(project(":Create"))
        }
    }
}

java.toolchain.languageVersion.set(JavaLanguageVersion.of(21))

dependencies {
    api(project(":forge"))
    api(project(":core"))
    api(project(":core-api"))
    api(project(":common-api"))
    api(project(":forge-api"))
    api(project(":common"))
}

// Register the upstream run configurations on the pack's IDEA project.
rootProject.pluginManager.apply(IdeaExtPlugin::class.java)
rootProject.pluginManager.apply("idea")
val packIdea = rootProject.extensions.getByType<IdeaModel>()
packIdea.project.settings.runConfigurations {
    registerFactory(JUnitExt::class.java) { name -> objects.newInstance(JUnitExt::class.java, name) }
    register<JUnitExt>("Core Tests") {
        vmParameters = "-ea"
        moduleName = "${packIdea.project.name}.core.test"
        packageName = ""
    }

    register<JUnitExt>("CraftOS Tests") {
        vmParameters = "-ea"
        moduleName = "${packIdea.project.name}.core.test"
        className = "dan200.computercraft.core.ComputerTestDelegate"
    }

    register<JUnitExt>("CraftOS Tests (Fast)") {
        vmParameters = "-ea -Dcc.skip_keywords=slow"
        moduleName = "${packIdea.project.name}.core.test"
        className = "dan200.computercraft.core.ComputerTestDelegate"
    }

    register<JUnitExt>("Common Tests") {
        vmParameters = "-ea"
        moduleName = "${packIdea.project.name}.common.test"
        packageName = ""
    }

    register<JUnitExt>("Forge Tests") {
        vmParameters = "-ea"
        moduleName = "${packIdea.project.name}.forge.test"
        packageName = ""
    }

    register<Application>("Standalone") {
        moduleName = "${packIdea.project.name}.standalone.main"
        mainClass = "cc.tweaked.standalone.Main"
        programParameters = "--resources=mods/CC-Tweaked/projects/core/src/main/resources --term=80x30 --allow-local-domains"
    }
}


packIdea.project.settings.compiler.javac {
    moduleJavacAdditionalOptions = rootProject.subprojects
        .filter { it.projectDir.parentFile == modules }
        .flatMap { project ->
            val sourceSets = project.extensions.findByType(SourceSetContainer::class.java)
                 ?: return@flatMap emptyList()
            sourceSets.map { sourceSet ->
                 val name = "${packIdea.project.name}.${project.name}.${sourceSet.name}"
                val compile = project.tasks.named(sourceSet.compileJavaTaskName, JavaCompile::class.java).get()
                name to compile.options.allCompilerArgs.joinToString(" ") {
                    if (it.contains(" ")) "\"$it\"" else it
                 }
            }
        }.toMap()
}
