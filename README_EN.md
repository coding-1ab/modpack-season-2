# Coding Lab Modpack Season 2

[한국어](README.md) · **English**

This is the monorepo for Coding Lab’s official Minecraft 1.21.1 modpack server.

[Installation and setup](#working-on-the-modpack-with-josh) · [Pushing changes](#branches-and-push-destinations) · [Building](#building-the-modpack) · [Individual mods](#working-on-individual-mods) · [Moving commits](#moving-commits-between-local-branches)

## Working on the modpack with Josh

We keeps the source code and commit histories of multiple mods in one repository.
[Josh](https://github.com/josh-project/josh) lets you build the entire modpack together
or work on a single mod with its original directory structure and history.

### 1. Install Josh

**You need the [Rust toolchain](https://rustup.rs/) to install Josh and run the Rust scripts in this repository.**
Installing the Josh CLI with Cargo gives you both `josh` and `josh-filter`.

```sh
cargo install josh-cli --locked --git https://github.com/josh-project/josh.git
```

### 2. Clone the modpack repository

```sh
JOSH_EXPERIMENTAL_FEATURES=1 josh clone https://github.com/coding-1ab/modpack-season-2.git -b josh-test :+filters/buildscript modpack-season-2
cd modpack-season-2
```

### 3. Set up remotes and branches with the script

Compile and run [add_remotes.rs](add_remotes.rs) from the root of your new clone.
The script fetches `raw` and each `mod-<name>` remote, then creates missing local branches.
It also registers each original repository as `upstream-<name>`. To fetch one explicitly,
run `git fetch upstream-Create`. The local `Create` branch keeps tracking `mod-Create`.

```sh
rustc add_remotes.rs
./add_remotes
```

Run `./add_remotes --ssh` to use SSH for GitHub and GitLab URLs on `raw`, `mod-*`,
and `upstream-*` remotes. Run the script
again without the option to switch back to HTTPS. Any separately configured push URLs
stay in place.

You can check the results with these commands.

```sh
git remote -v
git branch -vv --list josh-test nofilter Create
```

If you see `[raw/josh-test]` next to `nofilter` and `[mod-Create/mc1.21.1/dev]` next to
`Create`, you can start working on Create by running `git switch Create`.
Stay on `josh-test` to build the modpack.

> [!IMPORTANT]
> The script sets `push.default` to `upstream` for all worktrees in this repository.
> Use `git push` on `nofilter` and individual mod branches.
> **On `josh-test`, always use `JOSH_EXPERIMENTAL_FEATURES=1 josh push`.**

#### Rerunning setup

- The script fetches from `raw` and creates `nofilter` from `raw/josh-test` if it’s missing.
- If `add_remotes.rs` has changed, recompile it first with `rustc add_remotes.rs`.
- The script fetches the specified branch from each mod’s remote and creates missing local
  mod branches from **the history of your current local `nofilter` branch**. For example,
  it uses `:/mods/Create` for Create. If a new mod is only available on the remote, run
  `git pull --ff-only` on `nofilter` first, then switch back to `josh-test` and run the script.

#### Recording mod repositories

[upstreams](upstreams) uses Git config syntax. Each section names a directory under `mods/`.

```ini
[mod "create-new-age"]
    url = https://github.com/coding-1ab/create-new-age.git
    branch = 1.21.1-network
    upstream = https://gitlab.com/antarcticgardens/create-new-age.git
    upstream-branch = 1.21.1
```

`url` and `branch` identify where we push changes. `upstream` and `upstream-branch`
identify the original project and default to `url` and `branch` respectively.
Set `ignore-upstream = true` to skip upstream update checks. Setup still registers the remote. Overlay hash checks
still cover every mod because they compare local files against `nofilter`.

### How the Josh clone command and filters work

| Argument | Purpose |
| --- | --- |
| `JOSH_EXPERIMENTAL_FEATURES=1` | Enables experimental Josh features for this command. |
| `josh clone <URL>` | Clones the specified repository and registers the remote as `origin`. |
| `-b josh-test` | Selects the `josh-test` branch on the remote. |
| `:+filters/buildscript` | Applies the filter defined in [filters/buildscript.josh](filters/buildscript.josh) on the remote. Josh retrieves the file for you. |
| `modpack-season-2` | Names the local directory to create. |

#### What is a filter?

A Josh **filter** specifies how to transform a commit history. Josh applies the filter
to each commit to create a new history while preserving the original. Rewriting a commit
changes its hash. Reversing the transformation can restore the original hash.

For example, applying `:prefix=mods/Create` to the Create repository rewrites each commit
so that all files live under `mods/Create/`. The file contents stay the same, but the
commit hashes change and the history looks as though development began in `mods/Create/`.
When the only change was this path prefix, applying `:/mods/Create` moves the project
back to the repository root and restores the original tree hashes.

This repository uses **overlays** for modpack-specific build scripts.
Josh can’t project the same file to two paths in a filtered commit. The
`:+filters/buildscript` filter therefore excludes `overlay/mods/` from the filtered
tree and projects its contents only under `mods/`. Where the relative paths match,
the overlay replaces the mod’s original build script in the filtered history.

| Path in the filtered working directory | Corresponding file in the original repository |
| --- | --- |
| `mods/sable/neoforge/build.gradle` | `overlay/mods/sable/neoforge/build.gradle` |
| `mods/sable/neoforge/src/…` | `mods/sable/neoforge/src/…` |

When you push, Josh rewrites commits that edit an overlaid file so those edits apply
only to the overlay. For example, if you edit the `build.gradle` above and run `josh push`,
Josh applies your changes to the overlay path in the original repository. This keeps the
mod’s own build script intact and makes it easier to contribute upstream later.

## Branches and push destinations

| Local branch | Remote | Target branch | Purpose |
| --- | --- | --- | --- |
| `josh-test` | `origin` (Josh) | `josh-test` | Develop the modpack with the filter applied |
| `nofilter` | `raw` (Git) | `josh-test` | Inspect original files and add overlays |
| `Create` | `mod-Create` (Git) | `mc1.21.1/dev` | Work on Create independently |

### Contributing from `nofilter`

```sh
git switch nofilter
git pull --ff-only
# Edit the original files or overlays and commit your changes before pushing.
git push
```

When `nofilter` tracks `raw/josh-test`, `git push` has the same effect as `git push raw nofilter:josh-test`. You can check the actual upstream with `git branch -vv`.

If `git pull --ff-only` fails, run `git log --oneline --left-right 'HEAD...@{u}'`
to see which commits are unique to each side before deciding how to integrate them.

### Contributing from `josh-test`

> [!WARNING]
> **Always set `JOSH_EXPERIMENTAL_FEATURES=1` when running `josh push`.**
> The modpack’s build script filter uses experimental Josh features. If you omit this
> variable, a Josh CLI bug can cause Josh to rewrite commits incorrectly without reporting
> an error. The variable you set before the clone command applies only to that command.

Use Josh to pull the latest changes before you start, then commit your edits and push with Josh.

```sh
git switch josh-test
JOSH_EXPERIMENTAL_FEATURES=1 josh changes pull -R josh-test
# Edit the files and stage your changes with git add.
git commit -m "Update modpack build settings"
JOSH_EXPERIMENTAL_FEATURES=1 josh push
```

## Building the modpack

To build the mods in this repository, you need the following.

1. Java 25 for the Gradle daemon
2. Java 21 for Minecraft
3. At least 16 GB of RAM

Run `git switch josh-test` to return to the filtered branch before building the modpack.

Set `JAVA_HOME` to your JDK 25 installation directory before starting the Gradle daemon.

### Running the client

After making changes, use one of these commands to launch the client.

```sh
# Launch without signing in
./gradlew runClient

# Launch with authentication
./gradlew runClientAuth
```

Parallel execution is enabled by default. If you run low on memory, you can temporarily
disable it in `gradle.properties`.

## Working on individual mods

### Switching between the monorepo and a mod

Switch to the branch created by the setup script to work with the mod’s own build scripts
and commit history.

```sh
git switch Create     # Work on Create independently
git switch josh-test  # Return to the modpack
```

If the mod branch is missing, rerun the [setup script](#3-set-up-remotes-and-branches-with-the-script)
from the modpack root. To transfer changes between existing branches, see
[Moving commits between local branches](#moving-commits-between-local-branches).

### Contributing to the Create repository

On the `Create` branch, use standard Git commands to pull from and push to Coding Lab’s Create repository.

```sh
git switch Create
git pull --ff-only
# Edit Create and commit your changes before pushing.
git push  # Push to mc1.21.1/dev on mod-Create
```

Commits pushed to `mod-Create` don’t automatically appear in the modpack.
To include them, follow the Create → nofilter → josh-test steps below.

### Checking for upstream updates

After setting up the `upstream-*` remotes with `add_remotes`, run these commands from the modpack root:

```sh
rustc check_update.rs
./check_update
```

To check just one mod, run `./check_update Create` using its exact section name from
`upstreams`. Naming a mod explicitly overrides `ignore-upstream` for that run.

The script fetches each enabled mod’s upstream branch and uses `josh-filter` to extract
its history from your local `nofilter` branch. It lists commits present upstream but
missing from that history. Changes already on your fork still appear until you bring
them into `nofilter`. The script leaves your checkout and local branches in place.

### Cloning a single mod into a separate directory

To work on AppleSkin alone without cloning the whole monorepo, specify a directory filter
when you clone.

```sh
josh clone https://github.com/coding-1ab/modpack-season-2.git -b josh-test :/mods/AppleSkin ./AppleSkin
cd AppleSkin
josh changes pull -R josh-test
# Edit the files, review the changes, and commit them.
git add -p
git commit -m "Update AppleSkin"
josh push
```

This clone uses the modpack repository as its remote and `:/mods/AppleSkin` as its filter.
Pushing here sends changes to the modpack repository, whereas the Create example above
pushes directly to the mod’s repository.
You can push directly to AppleSkin if you want by setting refspec as commit hashes are same.

## Moving commits between local branches

You can move changes between the three branches without pushing to GitHub.
For example, to test changes to Create in the modpack, follow
**Create → nofilter → josh-test** in that order.

First, run `git status` and make sure your working directory is clean.
The next `josh-filter` invocation can change `FILTERED_HEAD`. After the filter succeeds,
review the result and merge or rebase it right away. The hash checker and diff generator
also run `josh-filter` internally, so avoid running either script between these steps.

### josh-test → nofilter

Apply commits made in the modpack to their original paths.

```sh
git switch josh-test
JOSH_EXPERIMENTAL_FEATURES=1 josh-filter --reverse --update HEAD :+filters/buildscript nofilter
git log -1 --stat nofilter
```

In the forward direction, `nofilter` is the input and `HEAD`, specified by `--update HEAD`,
is the output. With `--reverse`, Josh reads changes from the output, the current `josh-test`
branch, and **updates the input branch, `nofilter`**, using the path mappings in
`:+filters/buildscript`. For example, if you edited an existing overlay, `git log`
will show the file under `overlay/mods/`.

### nofilter → josh-test

After committing changes to the original source or adding a build script under
`overlay/mods/`, reapply the filter from the modpack branch.

```sh
git switch josh-test
JOSH_EXPERIMENTAL_FEATURES=1 josh-filter :+filters/buildscript nofilter
git rebase FILTERED_HEAD
```

Josh records the filtered result in `FILTERED_HEAD`. Git then reapplies the commits
unique to your current `josh-test` branch on top of that result.

### Create → nofilter

To bring commits from Create into the monorepo, prefix the file paths with `mods/Create/`
and merge the result into the unfiltered branch.

```sh
git switch nofilter
josh-filter :prefix=mods/Create Create
git merge FILTERED_HEAD
```

### nofilter → Create

To bring changes made directly under `mods/Create/` on the unfiltered branch back to
the Create branch, apply the same filter used to extract Create, then rebase your local
Create commits onto the result.

```sh
git switch Create
josh-filter :/mods/Create nofilter
git rebase FILTERED_HEAD
```

## Writing and reviewing overlays

### Why keep overlays close to the originals?

We keep each file in `overlay/mods` as close to its upstream counterpart as possible.
This makes it easier to review the differences later.
Version bumps and changes to dependency declarations are ok since they are simple and easy to spot, but switching build plugins or changing the indentation style or width introduces so much noise and should be avoided.

### Reviewing overlays

From the repository root, run `rustc generate_diffs.rs` to compile the script.
It compares overlays with the original files on `nofilter` and writes the results to `diffs/`.
By default, it reads the committed overlays from `nofilter`.
Use `--local` to review the files in your working tree, including uncommitted changes.

```sh
# Review all committed overlays.
./generate_diffs

# Review only the committed overlays for AppleSkin.
./generate_diffs ./mods/AppleSkin

# Review all overlays in your working tree.
./generate_diffs --local

# Review only the local overlays for Create.
./generate_diffs --local ./mods/Create
```

## Pitfalls

### A new overlay doesn’t appear

When adding an overlay for the first time, create the file under `overlay/mods/` on
`nofilter` and commit it. If its contents are identical to the original, the filtered
result looks the same before and after the change, so Josh may miss it. Add the settings
the modpack needs or a comment explaining the overlay’s purpose, then reapply the filter.
