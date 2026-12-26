package appengbuild;

import org.gradle.api.Plugin;
import org.gradle.api.Project;
import org.gradle.api.plugins.JavaPluginExtension;
import org.gradle.api.tasks.compile.JavaCompile;
import org.gradle.jvm.toolchain.JavaLanguageVersion;

import java.util.Collections;

public class ProjectDefaultsPlugin implements Plugin<Project> {
    @Override
    public void apply(Project project) {
        project.setGroup("org.appliedenergistics");

        var java = project.getExtensions().getByType(JavaPluginExtension.class);

        // Enable javadoc and sources
        java.withSourcesJar();
        java.withJavadocJar();

        java.toolchain(spec -> {
            spec.getLanguageVersion().set(JavaLanguageVersion.of(project.property("java_version").toString()));
        });

        // ensure everything uses UTF-8 and not some random codepage chosen by Gradle
        project.getTasks().withType(JavaCompile.class, ProjectDefaultsPlugin::setupCompiler);

        String projectVersion = getProjectVersion(project);
        project.setVersion(projectVersion);
        project.getLogger().lifecycle("AE2 Version: {}", projectVersion);
        project.getTasks().register("printProjectVersion", PrintProjectVersion.class);
    }

    private String getProjectVersion(Project project) {
        // The pack's version and Git tags describe the whole repository.
        if (project != project.getRootProject()) {
            return project.getProviders().gradleProperty("ae2_version").get();
        }

        String tag = System.getenv("TAG");

        if (tag != null && !tag.isEmpty()) {
            if (!tag.startsWith("neoforge/v")) {
                throw new IllegalArgumentException("Tags for the neoforge version should start with neoforge/: " + tag);
            }
            return tag.substring("neoforge/v".length());
        } else {
            // Use Gradle's Provider API for configuration cache support
            var versionProvider = project.getProviders()
                    .gradleProperty("version")
                    .orElse("")
                    .flatMap(version -> {
                        if (!version.isBlank()) {
                            return project.getProviders().provider(() -> version);
                        }

                        // Custom version source provider
                        return project.getProviders().of(ProjectVersionSource.class, spec -> {
                            ProjectVersionSource.ProjectVersionSourceParams params = spec.getParameters();
                            params.getDefaultBranches().addAll(
                                    "main",
                                    "neoforge/" + project.getProperties().get("minecraft_version")
                            );
                            params.getProjectRoot().set(project.getProjectDir());
                        });
                    });

            return versionProvider.get();
        }
    }

    private static void setupCompiler(JavaCompile task) {
        var options = task.getOptions();
        options.setEncoding("UTF-8");
        options.setDeprecation(false);
        Collections.addAll(
                options.getCompilerArgs(),
                "-Xmaxerrs", "9999"
        );
    }
}
