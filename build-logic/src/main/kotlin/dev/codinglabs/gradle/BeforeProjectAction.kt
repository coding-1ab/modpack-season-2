package dev.codinglabs.gradle

import org.gradle.api.IsolatedAction
import org.gradle.api.Project
import org.gradle.api.artifacts.ProjectDependency
import org.gradle.api.artifacts.ModuleDependency
import org.gradle.api.file.ArchiveOperations
import org.gradle.api.file.DuplicatesStrategy
import org.gradle.api.provider.ListProperty
import org.gradle.api.tasks.Sync
import org.gradle.api.tasks.Delete
import org.gradle.api.tasks.SourceSetContainer
import org.gradle.jvm.tasks.Jar
import org.gradle.kotlin.dsl.add
import org.gradle.kotlin.dsl.named
import org.gradle.kotlin.dsl.register
import org.gradle.kotlin.dsl.support.serviceOf
import org.gradle.language.jvm.tasks.ProcessResources

@Suppress("UnstableApiUsage")
class BeforeProjectAction(
    private val mods: ListProperty<ModConfig>,
    private val extras: ListProperty<ExtraModConfig>
) : IsolatedAction<Project> {
    override fun execute(project: Project) {
        val archive = project.serviceOf<ArchiveOperations>()
        val isRoot = project.rootProject == project

        project.pluginManager.withPlugin("java") {
            // Architectury Loom owns this configuration itself. Letting this hook
            // create it first makes Loom fail while applying its plugin.
            if (project.pluginManager.hasPlugin("dev.architectury.loom")) {
                return@withPlugin
            }

            val sourceSet = project.extensions.getByType(SourceSetContainer::class.java)
            project.configurations.maybeCreate("localRuntime")
            val transitive = project.configurations.create("transitive") {
                isTransitive = true
            }
            val nonTransitive = project.configurations.create("nonTransitive") {
                isTransitive = false
            }

            val jarDestination = project.file("createdModJars")
            val createModJars = if (isRoot) {
                val clearModJars = project.tasks.register<Delete>("clearModJars") {
                    delete(jarDestination)
                }
                project.tasks.register<Sync>("createModJars") {
                    group = "distribution"
                    description = "Collect the modpack's deployable JARs and extra mod list."
                    mustRunAfter(clearModJars)
                    duplicatesStrategy = DuplicatesStrategy.FAIL
                    from(project.tasks.named<Jar>("jar"))
                    from(project.project(":updater").tasks.named<Jar>("shadowJar"))
                    // Only direct mod dependencies ship separately. Helper projects
                    // such as core-api and Sable's embedded Rapier stay out of the pack.
                    project.configurations.getByName("implementation").dependencies
                        .withType(ProjectDependency::class.java).forEach { dependency ->
                            val mod = project.project(dependency.path)
                            val archiveTask = if (mod.plugins.hasPlugin("com.gradleup.shadow")) "shadowJar" else "jar"
                            from(mod.tasks.named<Jar>(archiveTask))
                        }
                    from(project.file("extra_mods.txt"))
                    into(jarDestination)
                }
            } else {
                null
            }

            mods.get().forEach { mod ->
                val includeTransitive = mod.includeTransitive

                mod.modProjects.forEach { modProject ->
                    val notation = modProject.dependencyNotations.first()
                    val shouldUnpack = modProject.shouldUnpack
                    if (!shouldUnpack) {
                        return@forEach
                    }

                    val dependency = project.dependencies.create(notation) as ModuleDependency
                    val separator = notation.indexOf(':')
                    val artifactId = notation.substring(separator + 1)
                    val sourceSetName = artifactId.replace('.', '-')
                    val sourceArtifactContainer = "${sourceSetName}nonTransitive"
                    val sourceArtifactContainerConfig = project.configurations.create(sourceArtifactContainer) {
                        isTransitive = false
                    }

                    sourceSet.register(sourceSetName) {
                        val moduleOutput = this.output
                        project.dependencies.add("localRuntime", moduleOutput)

                        if (includeTransitive) {
                            project.dependencies.add("nonTransitive", dependency) {
                                isTransitive = false
                            }
                            project.dependencies.add("transitive", dependency) {
                                isTransitive = true
                            }
                        }

                        project.dependencies.add(sourceArtifactContainer, dependency) {
                            isTransitive = false
                        }

                        val unzipped = sourceArtifactContainerConfig.elements.map { elements ->
                            val jar = elements.singleOrNull()!!
                            archive.zipTree(jar)
                        }

                        project.tasks.named<ProcessResources>(processResourcesTaskName) {
                            from(unzipped)
                            duplicatesStrategy = DuplicatesStrategy.WARN
                        }

                        // Keep any legacy composite artifacts intact as well.
                        createModJars?.configure { from(sourceArtifactContainerConfig) }

                    }
                }
            }

            val transitiveOnly = transitive.minus(nonTransitive)
            project.dependencies.add("localRuntime", transitiveOnly)

            for (extra in extras.get()) {
                if (extra.devExclude) {
                    continue
                }
                project.dependencies.add("localRuntime", extra.dependency) {
                    isTransitive = false
                }
            }
        }
    }
}
