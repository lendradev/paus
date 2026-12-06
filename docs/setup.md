---
title: Setup and build recipe
date: 2026-12-06
status: draft
tags: [setup, build, docker, cargo]
---

# Setup and Build Recipe

## Building in a container

Rust builds are heavy work, so they run inside a container with explicit CPU,
memory, and PID limits rather than directly on the host. Never let a build
consume the whole machine.

The recipe below was verified on 2026-12-06 for this workspace. It runs a Rust
build on the host inside a container, capped at about 30% of the CPU, with the
Cargo cache and target directory kept on external storage.

```bash
docker run --rm --name paus-build \
  --user "$(id -u):$(id -g)" \
  --cap-drop=ALL --security-opt no-new-privileges \
  --memory 2g --cpus 1 --pids-limit 256 \
  --tmpfs /tmp:rw,noexec,nosuid,nodev,size=256m,mode=1777 \
  -e CARGO_HOME=/cargo-home -e HOME=/cargo-home \
  -e RUSTUP_HOME=/cargo-home/.rustup -e RUSTUP_AUTO_INSTALL=0 \
  -v "$PWD":/work:rw \
  -v <cargo-cache-dir>:/cargo-home:rw \
  -v <cargo-target-dir>:/cargo-target:rw \
  -w /work \
  docker.io/library/rust:1.100.1-slim-bookworm \
  sh -c 'export CARGO_TARGET_DIR=/cargo-target && cargo build --workspace'
```

Replace `<cargo-cache-dir>` and `<cargo-target-dir>` with directories on
storage that is outside the internal disk, so repeated builds reuse the
compiled dependencies instead of re-downloading them.

### Things that bit, and why

| Symptom | Cause | Fix |
|---|---|---|
| `failed to create directory /cargo-target/debug: Permission denied` | The image's entrypoint created the mount point as root before the container dropped to the user | Create the directory on the host and `chmod 777` it, or mount a path that already exists with the right owner |
| `toolchain 'stable' is not installed` | `rust-toolchain.toml` pinned the moving `stable` channel, but the image ships only `1.100.1` | Pin the exact version in `rust-toolchain.toml` |
| `toolchain '1.100.1' is not installed` | `RUSTUP_HOME` pointed at the image's read-only `/usr/local/rustup`, while the toolchain was installed into a different home | Point `RUSTUP_HOME` at the writable cache mount (`/cargo-home/.rustup`) for both the install and the build |
| `cargo-fmt is not installed` | The slim image ships without rustfmt or clippy | `rustup toolchain install 1.100.1 --component rustfmt --component clippy` into the mounted cache, so later runs reuse it |

The last one is worth doing once: with the components in the cache, every later
build gets fmt and clippy for free.

### Image

`docker.io/library/rust:1.100.1-slim-bookworm`, digest
`sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc`.

Pinned to a specific patch release because `rust-toolchain.toml` pins the same
version. The tag is deliberately not `latest`.

## CPU cap

`--cpus 1` on a 4-core machine is 25% of the cores, which satisfies the "about
30%" rule. Raise to `--cpus 2` only when the host is idle: load1 below 1.0 and
free RAM above 25%.

## Building on Linux

GPUI pulls in the native toolchain and the platform libraries for Wayland, X11,
and Vulkan. On Debian or Ubuntu, install them with:

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential \
  pkg-config \
  libvulkan-dev \
  libwayland-dev \
  libx11-dev \
  libxkbcommon-dev \
  libxkbcommon-x11-dev \
  libfontconfig1-dev \
  libfreetype6-dev \
  libharfbuzz-dev \
  libssl-dev \
  libasound2-dev
```

| Package | Why it is needed |
|---|---|
| `build-essential` | C and C++ toolchain required to compile native crates |
| `pkg-config` | Locates the system libraries below at build time |
| `libvulkan-dev` | Vulkan headers, required by the Linux GPU backend |
| `libwayland-dev` | Wayland protocol headers for the Wayland window backend |
| `libx11-dev` | X11 headers for the X11 window backend |
| `libxkbcommon-dev` | Keyboard layout handling |
| `libxkbcommon-x11-dev` | X11-specific keyboard handling |
| `libfontconfig1-dev` | Font discovery through fontconfig |
| `libfreetype6-dev` | Font rasterization |
| `libharfbuzz-dev` | Text shaping |
| `libssl-dev` | TLS for the HTTP client stack |
| `libasound2-dev` | ALSA development files. Paus does not use audio today; it is listed because the CI dependency set carries it |

The CI workflow installs a subset of these packages on every push, so a change
that breaks the system dependency list fails there first.

## Moving to a shared build machine

Paus is still light: three crates and few external dependencies, so the host
container is the right place. Move when the dependency count makes the cold
build long, or when artefacts get large.

When a shared build machine is used, keep the same discipline there: run the
build inside a container with explicit CPU, memory, and PID limits, keep the
Cargo cache and `CARGO_TARGET_DIR` on storage outside the internal disk, and
reuse them between runs.
