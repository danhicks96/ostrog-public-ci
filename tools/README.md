# Development tools

[Root map](../README.md#architecture-map) · [Contributing](../CONTRIBUTING.md) · [Headless tools](../crates/hf-cli/README.md)

| Path | Purpose |
|---|---|
| [docs](docs/) | Generate/check code-derived reference and data map contracts |
| [tests](tests/) and [CI](ci.sh) | Local verification; see [hosted jobs](../.github/workflows/ci.yml) for public scope |
| [perf](perf/) and [soak](soak/) | Frame and long-run probes |
| [art](art/) and [audio](audio/) | Asset generation inputs and recipes |
| [Wood run](art/hearth/) | Standalone motion, material and silhouette review at watch and arrival zoom |
| [shots](shots/) and [Godot tooling](godot/) | Client verification and capture |
| [hygiene](hygiene/) and [privacy](privacy/) | Public source checks and privacy tooling |

## Build and release

[Launcher](../crates/hf-launcher/src/), [update library](../crates/hf-update/src/),
[release CLI](../crates/hf-release/src/) and [release helpers](release/) have distinct entry points.
Use [the release reference](../docs/REFERENCE.md) and [contributor policy](../CONTRIBUTING.md);
a local build, green CI job or git tag does not itself publish anything.

For code pull requests, hosted Linux Rust tests use three disjoint nextest
slices with the same default profile. The `rust` check is the combined verdict.
A green individual slice is not the whole suite. Test fixtures are generated
on each runner, and formatting, Clippy, provenance, documentation tests and
generated-reference checks run once. Linux/Windows digest parity remains a
separate check.

### Linux runtime baseline

For the Ubuntu 22.04 x86-64 baseline (glibc 2.35), build the launcher and
native bridge against that userspace with the repository's pinned Rust toolchain.
A newer build host can make the launcher require newer glibc symbols even when
the Godot export itself still starts on the older userspace.

```sh
cargo build --locked --release -p hf-launcher -p hf-godot
OSTROG_LINUX_GLIBC_MAX=2.35 tools/package_linux.sh <version>
```

With a ceiling set, the packager uses GNU `readelf` to check the staged Godot
executable, native bridge, and portable launcher before writing the archives.
It rejects an incompatible binary without replacing an earlier result.
This check is not a substitute for starting the extracted packages, saving
and loading on the selected baseline. For a build from a newer userspace,
choose the intended ceiling explicitly and document the runtime floor with
the release. Do not copy a host libc into the archive. Rehearsals can leave
the ceiling unset.
