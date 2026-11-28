# 06 — Build container

A Docker image with Android SDK + NDK + Rust + cargo-ndk, so nothing gets
installed on the host.

## Two images

`docker-compose.yml` defines two build services with the same SDK, NDK and
Rust toolchain; `build.sh` picks one through `JELLYBEAM_BUILD_SERVICE`:

- **`android-build-arm64`** (`Dockerfile.arm64`, the default on Apple
  Silicon): a native `linux/arm64` Debian image. Gradle, Kotlin, JVM unit
  tests, lint, R8, rustc and cargo run native. Google ships `aapt2` and the
  NDK toolchain for Linux as x86_64 only, so those two run under Rosetta:
  the image installs the x86_64 glibc multiarch libraries
  (`libc6:amd64` and friends) and OrbStack executes amd64 ELF binaries
  inside the arm64 container. Measured on the same forced gate (app Kotlin
  compile + unit tests + lint): about a third of the wall time and well
  under half the CPU seconds of the amd64 image.
- **`android-build`** (`Dockerfile`): the original `linux/amd64` image,
  fully emulated under Rosetta. Kept as the fallback; select it with
  `JELLYBEAM_BUILD_SERVICE=android-build ./build.sh <cmd>`.

Each service has its own Gradle home and cargo registry volumes and its
own `CARGO_TARGET_DIR` (`core/target-docker` vs `core/target-docker-arm64`),
since host-arch artifacts differ; they share the debug keystore volume and
the bind-mounted repo, including `app/build/` and `app/src/main/jniLibs/`
(Android-side outputs are host-independent).

## What's inside

- amd64 image: `eclipse-temurin:21-jdk`, `linux/amd64`; arm64 image:
  `debian:trixie-slim` with `openjdk-21-jdk-headless`, plus the x86_64
  runtime libraries for `aapt2` and NDK clang
- Android cmdline-tools, `platforms;android-36`, `build-tools;35.0.0`,
  `platform-tools`
- NDK `28.2.13676358` (newest stable side-by-side NDK at build time) at
  `ANDROID_NDK_HOME`
- Rust via rustup, pinned by `core/rust-toolchain.toml`; targets
  `aarch64-linux-android`, `x86_64-linux-android` and
  `armv7-linux-androideabi`; `cargo-ndk` at the version the Dockerfiles pin
- `GRADLE_USER_HOME=/app/.gradle-home`, `CARGO_HOME=/opt/cargo`

## Usage

```
./build.sh image  # build the Docker image (first time, or after Dockerfile changes)
./build.sh core   # cross-compile core/ (media-cache, jellyfin-api, jellyfin-core) for Android
./build.sh test   # cargo test --workspace inside the container (host arch), then Gradle unit tests
./build.sh check  # pre-commit gate: Kotlin unit tests (release variant) + lint (no APK)
./build.sh check-fast [package]  # iteration gate: unit tests only, offline; optional dotted package prefix
./build.sh build  # debug APK (Gradle drives cargo-ndk + uniffi-bindgen)
./build.sh release # R8-minified release APK + its Baseline Profile .dm
./build.sh install # host-side: sideload the release APK together with the .dm
./build.sh shell  # interactive bash in the container
```

Pick the amd64 service only when the arm64 image will not build or run on
your host (an Intel machine, or a Docker runtime without amd64 emulation
inside arm64 containers): `JELLYBEAM_BUILD_SERVICE=android-build`.

## Build admission

Every worktree's build container shares one Docker VM, and two full Gradle
builds can exhaust it (the daemon is OOM-killed, cargo links fail on missing
`rcgu.o` files). So every `build.sh` command that runs Gradle or cargo, and
`tools/gate.sh` once per run, first takes a slot in a host directory shared by
all checkouts (`${XDG_CACHE_HOME:-~/.cache}/jellybeam/build-slots`,
`tools/build-admission.sh`):

- Every build reads the VM's `MemAvailable` (inside the container; `docker
  stats` misses swap), even the first, because builds from checkouts without
  admission hold no slot.
- A lone build with at least `JELLYBEAM_SOLO_BUDGET_MB` (default 6144) free
  runs uncapped, keeping `gradle.properties`' heap and its warm daemon.
- With at least `JELLYBEAM_BUILD_BUDGET_MB` (default 4096) free, and fewer than
  `JELLYBEAM_MAX_BUILDS` (default 2) running, it runs capped to fit the budget:
  Gradle `-Xmx3g`, 2 workers, a single-use daemon, and 2 cargo jobs
  (`JELLYBEAM_CAPPED_GRADLE_OPTS`, `JELLYBEAM_CAPPED_CARGO_JOBS`).
- Otherwise it waits in FIFO order, printing a `build-queue:` line every
  minute naming what it waits on. After `JELLYBEAM_BUILD_MAX_WAIT_MIN`
  (default 90) it fails with exit 75 (`gate.sh`: 3).

A warm daemon holds GBs after its build, so a checkout stops its own idle
Gradle and Kotlin daemons when it releases a slot with builds queued, or once
while it waits after the head of the queue found memory alone blocking it with
no build running. If that is not enough, it then stops idle daemons in the
other checkouts' build containers, once: idle means no Gradle client, cargo or
rustc runs there, so a build started outside `build.sh` is never touched. The
wait line also names the largest container. A slot whose process died is reclaimed
by the next waiter. Nested `build.sh`
calls run under their parent's slot. `JELLYBEAM_BUILD_QUEUE=off` bypasses all
of this. Builds started outside `build.sh` (a bare `docker compose exec`) hold
no slot and only show up as lower free memory. Tests:
`tools/test/build-admission-test.sh` (fake `docker` on `PATH`).

## Host test target

`./build.sh test-rust` and `lint-rust` (and so `tools/gate.sh`) build into
`JELLYBEAM_HOST_TARGET_DIR` (default `/var/tmp/jellybeam-host-target`) inside
the container, not the bind-mounted `core/target-docker-arm64`: host-target
links on the bind mount failed on missing `rcgu.o` files, and a container-local
target linked cleanly. The first run in a new container compiles cold; the
target lives until the container is recreated. APK builds keep the shared
target, which worktree cache seeding copies.

## Local substation checkout

`core/ass-render` pins substation (the styled-subtitle renderer) to a git
commit. To build against a local checkout instead, keep both gitignored
files below; never commit either, or a local path.

- `core/.cargo/config.toml` patches the git source with a path relative to
  `core/`, so the same file resolves on the host and in the container:

  ```toml
  [patch."https://github.com/packetinspector/substation"]
  substation = { path = "../../substation" }
  ```

- `docker-compose.override.yml` mounts that checkout read-only at
  `/substation` for both services (`- <checkout>:/substation:ro`), then
  `docker compose up -d --force-recreate <service>`.

With the patch active, cargo rewrites the substation entries of
`core/Cargo.lock` without their git source; commit `Cargo.lock` only as
generated with the patch moved aside. Gradle reruns cargo when the
checkout's sources change.

## Patched Media3

`androidx.media3:media3-exoplayer` ships as `1.11.1-jb1`: Google's 1.11.1
with upstream commit 4c95cd9 (androidx/media#3407, released in 1.12) backported.
Without it a passthrough AudioTrack's position can read 2^32 frames ahead
after a seek, which stalls playback or steps the clock (docs/18 §5.1). 1.12
itself needs minSdk 24 (its release notes) and compileSdk 37 (its AARs'
`minCompileSdk`).

- `tools/media3-patch/build.sh` recompiles only the two classes the patch
  touches (`AudioTrackPositionTracker`, `DefaultAudioSink`) from the tag-1.11.1
  sources and swaps them into the released AAR; every other entry is
  byte-identical. It first proves the toolchain: the unpatched sources must
  compile to the released class set with the same members and instructions,
  or it stops. Inputs are pinned by sha256
  in `inputs.sha256`; the output's sha256 is `output.sha256`.
- `build.sh --check` rebuilds in a temp dir and compares with the committed
  AAR. Run it after any change under `tools/media3-patch/`.
- The AAR and its POM live in `third_party/maven`, a repository Gradle reads
  for that one version only (`settings.gradle.kts`). The root
  `build.gradle.kts` substitutes every request for `media3-exoplayer`
  (ours, the `media3-common` constraint, the ffmpeg AAR's 1.9.0) with it; check
  with `./gradlew :app:dependencyInsight --configuration releaseRuntimeClasspath
  --dependency androidx.media3:media3-exoplayer`.
- Moving to another Media3 version: drop the substitution, the repository
  and the catalog entry together, once that version carries the fix.

## Running a debug build on an emulator or device

`install` is release-only. A debug APK goes on with plain `adb` from the
host, against a single attached device or with `ANDROID_SERIAL` set:

```sh
./build.sh build
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n tv.jellybeam/.MainActivity
```

A debug install carries no Baseline Profile, so its cold start is not the
number to judge; measure on `release` + `install` (docs/10). The emulator
reaches a server on the host at `10.0.2.2` (docs/05 "Test servers").

## Testing

Fastest to slowest, by scope:

- `./build.sh check-fast [package]` — offline Kotlin unit tests only, no lint; pass a
  dotted package prefix (e.g. `tv.jellybeam.player`) to narrow the run.
- `./build.sh check` — the pre-commit gate: `testReleaseUnitTest` + `lintDebug`, no APK. It first runs `tools/check-cancellation.sh`, which scans `app/src/main` (test sources are out of scope) and fails on a bare `runCatching` line not pinned in `tools/cancellation-allowlist.txt`.
- `./build.sh test` — `cargo test --workspace` inside the container (host arch; set
  `JELLYBEAM_TEST_JOBS` to change cargo's parallel jobs, default 2, which keeps the
  memory-limited container from being exhausted), then
  the full Gradle `testReleaseUnitTest` run. `test-rust` is the cargo half alone; `lint-rust`
  runs `cargo fmt --check` and clippy with warnings as errors.

One Kotlin test class: `./build.sh shell`, then inside the container
`./gradlew testReleaseUnitTest --tests 'tv.jellybeam.player.SomeTest'`.

Rust, run from `core/` inside the container (`./build.sh shell`) or on the host if you
have the toolchain installed:

```sh
cargo test --workspace
cargo nextest run --workspace   # if installed; faster, same coverage
cargo fmt --check
cargo clippy --workspace -- -D warnings
```

Live tests that need a running Jellyfin dev server (and, for Seerr, a Jellyseerr
instance — see docs/05 "Test servers") are `#[ignore]`d by default and run explicitly:

```sh
cargo test -p jellybeam-ffi -- --ignored live_sign_in
cargo test -p jellybeam-ffi -- --ignored live_seerr
cargo test -p jellybeam-ffi --test live_local_server -- --ignored --nocapture
```

The last one also has a negative-control variant gated behind
`--features live-test-knobs`; both read `JELLYBEAM_DEV_SERVER_URL`.

## Workflow scripts

Repeatable session tooling under `tools/`; each takes `--help`. Device serials come from
`internal/device.env` (`TV`, `EMU`) when present, else the same env vars.

- `tools/gate.sh [--rust-only|--kotlin-only|--fast <pkg|crate> [test]] [--keep-lock]` — the gates
  (`build.sh test-rust`, `lint-rust`, `check`, and the launcher icon check
  `tools/launcher-icon/check.py`) under timeouts, one summary line, logs in a temp dir.
  Copies `core/Cargo.lock` aside and back without git, and queues for a build slot first
  ("Build admission").
- `tools/scorecard.sh BASE HEAD [--md]` — production/test lines per language (comments and
  blanks stripped, Rust `#[cfg(test)]` mods as tests), coordination counts, and every new type,
  FFI export, settings field and file by name. Works on `git archive` snapshots, read-only.
- `tools/perf-ab.sh A B [--rounds 8] [--device emu|tv] [--metrics cold,ttff,dwell]` — A/B speed
  of two refs or APKs: builds missing release APKs in throwaway worktrees first, installs each with
  its `.dm` and checks dexopt, then runs A/B/A/B and B/A/B/A rounds and prints median, IQR and n per
  metric with a verdict (`unchanged` unless the IQRs separate in both orders). The TV gets a busy
  check first and its signed-in account is never touched.
- `tools/status.sh [--no-devices]` — branch, dirty files, ahead/behind, worktrees, and per device
  the installed version, dexopt status and whether the app is in front. Read-only, no input sent.
- `tools/emu-signin.sh [showcase|dev12]` — clears the app's data on the emulator and signs in with a
  password (showcase defaults, or `JB_SERVER`/`JB_USER`/`JB_PASS`), succeeding when Home shows.
- `tools/ffmpeg-launches.sh [--seconds N] [--runs N] [--seek-presses N] NAME...` — plays each
  named item on the emulator, presses Back, and counts the server's ffmpeg launches for that file
  from `docker logs` (docs/18 §7); set the app's Quality mode first.
- `tools/sp-loop.sh [--server dev12|jswarrm] [--to N] [--skip L]` — the Watch Together device loop
  (docs/28 §9): two emulators (host and guest, D-pad only) plus a REST/socket bot as the third
  member, from snapshot load through create, join, start, pause, seeks, a 22-press seek burst, a
  network drop, end of queue and leave. Drift comes from paired frame-counter captures read by
  template match (`tools/sp-loop/frames.py`). PASS/FAIL per step and a summary; accounts from a
  gitignored env file, screenshots and logs under `internal/syncplay/runs/`. Emulator serials only.

## Signing releases

`./build.sh release` signs with `keystore.properties` when present and otherwise
with the debug key; a debug-signed APK is for local installs only and
`tools/releases/prepare.py` rejects it as not publishable. To sign with a real key,
drop a gitignored `keystore.properties` at the repo root with four keys:

```
storeFile=path/to/your.keystore
storePassword=...
keyAlias=...
keyPassword=...
```

`storeFile` resolves relative to the repository root. `app/build.gradle.kts` picks
this up automatically when the file is present and falls back to the debug keystore
when it isn't (`build.sh release` prints a warning in that case).

## Releases

Releases are built locally with `./build.sh release`; there is no CI. The APK at
`app/build/outputs/apk/release/app-release.apk` is what gets attached to a GitHub
release. Archive the R8 mapping file alongside it — `build.sh` already copies it to
`internal/mappings/<pg_map_id>.txt` — because crash reports name the map id and only
that file can retrace them.

What the release APK is built with, so nothing ships half-optimized:

- Kotlin: R8 full mode with resource shrinking, plus the embedded Baseline Profile.
- Rust core: `core/Cargo.toml` `[profile.release]` sets fat LTO on one codegen unit. It must
  never set `strip`: uniffi-bindgen's library mode reads its metadata from the `.so`'s
  `.symtab`. AGP strips the packaged copy instead, which needs `ndkVersion` in
  `app/build.gradle.kts` to match the image's NDK; with no match AGP silently packages the
  unstripped library.
- 32-bit ARM: the Rust code is built with `+neon` (`cargoNdkBuild` in `app/build.gradle.kts`),
  as the NDK already builds the bundled C (SQLite, ring) and FFmpeg. Nothing newer: no VFPv4,
  no `target-cpu`. `llvm-readelf -A` on the armeabi-v7a `libjellybeam_core.so` must read
  ARM v7 / VFPv3 / NEONv1. Measured on a TV, `+vfp4` gained nothing: substation picks its
  VFPv4/NEON kernels at run time.
- ABIs: `abiFilters` keeps only the three slices the core is built for. JNA's AAR brings
  x86, mips and armeabi copies of `libjnidispatch.so`; packaged, they let such a device
  install an APK that has no core to load.

After `install`, the dexopt line must read `status=speed-profile`; the script says so when it
does not. `status=verify` means the install carried no profile (a plain `adb install`), and
every cold start runs interpreted until the next background dexopt.

`release` also copies the R8 mapping to `internal/mappings/<pg_map_id>.txt`
(gitignored). A crash report's frames name the `pg_map_id` of the build they
came from; retrace them with that file, not with whatever the last build left in
`app/build/outputs/mapping/release/`:

```bash
retrace internal/mappings/<pg_map_id>.txt crash.txt
```

`install` is the one command that runs on the host, not in the container:
it needs the host `adb` and a single connected device, or `ANDROID_SERIAL`
set to the target when more than one is attached (the TV beside a running
emulator). It picks the `.dm`
whose API bucket matches the device (from
`app/build/outputs/apk/release/output-metadata.json`) and runs
`adb install-multiple` so ART compiles the app against the embedded
Baseline Profile at install time -- no manual `cmd package compile` ritual
afterwards. It refuses to install while the app's playback Activity is
resumed on the device (`--force` overrides). Devices below API 28, or an
APK installed by other means, still get the profile: ProfileInstaller
writes it on first launch and the next background dexopt compiles it (see
docs/10-perf-logging.md, "Profile status", to verify).

`core` runs `cargo ndk -t arm64-v8a -t x86_64 -t armeabi-v7a build --release
-p media-cache -p jellyfin-api -p jellyfin-core -p jellybeam-ffi` (explicit
`-p` flags, not `--workspace`), proving rusqlite's bundled SQLite C code and
rustls/ring both cross-compile with the NDK toolchain. Output lands under the
service's `CARGO_TARGET_DIR`, `core/target-docker-arm64/` for the default
service and `core/target-docker/` for the amd64 one, in
`{aarch64,x86_64,armv7}-linux-android*/release/`, including
`libjellybeam_core.so` — the cdylib the Android app loads. `build` and
`release` do not need `core` first: Gradle drives cargo-ndk itself and copies
the libraries into `app/src/main/jniLibs/`.

Each service sets its own `CARGO_TARGET_DIR` (docker-compose) so container
builds never share a target dir with host `cargo` — different toolchains
would clobber each other's caches.

## Cache volumes

The whole repo root is mounted at `/app`. Named volumes persist across runs:

- `gradle-cache` / `gradle-cache-arm64` → `/app/.gradle-home`
- `cargo-registry` / `cargo-registry-arm64` → `/opt/cargo/registry` (crates.io index + sources)
- `android-keystore` → `/root/.android` (shared by both images)

`core/target/` itself is *not* a named volume — it's part of the bind-mounted
repo root, so build output is visible on the host (and already gitignored).

### Unpublished update assets

`./build.sh release` builds the signed production candidate. Prepare its
APK, SDK-matched Baseline Profiles and GitHub metadata with
[tools/releases/prepare.py](../tools/releases/README.md); preparation never
publishes. `./build.sh update-fixture <code>` builds an isolated, minified
HTTPS emulator fixture after generating its local test CA. Production release
validation rejects fixture transport and debug signing. See
[the emulator flow](../tools/updates/README.md) and [docs/26](26-app-updates.md).
