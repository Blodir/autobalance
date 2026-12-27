(slop)

# Autobalance for Elixir

The Hex package downloads its native library from GitHub Releases. Precompiled
binaries are available for Linux glibc x64 and ARM64, macOS x64 and ARM64, and
Windows x64 (MSVC). Rustler Precompiled verifies each download against the
SHA-256 checksum in the package.

## Develop locally

Use a repository checkout to build the NIF from source. Install Rust 1.93 or
later, a linker for your target, and Elixir 1.19.4 or later with a compatible
Erlang/OTP release. CI uses Elixir 1.19.5 and OTP 28.5.

From the repository root, run the following.

```sh
cd bindings/elixir
mix local.hex --force
mix deps.get --check-locked
mix test
```

## Prepare a Hex release

1. Set the version in `bindings/elixir/mix.exs` and push a matching tag such as
   `v0.1.0` to the public GitHub repository. eg. `git tag v0.1.0 && git push origin v0.1.0 && git push`
2. Wait for **Build and package** to finish. The workflow uploads the NIFs to
   the GitHub Release, generates their checksums, and validates the Hex
   tarball in a clean Elixir consumer.
3. Download the `hex-autobalance-<version>` workflow artifact. In a checkout
   of the tag, copy `release-source.txt` and
   `checksum-Elixir.Autobalance.Native.exs` from that artifact into
   `bindings/elixir/`. Then run the following from `bindings/elixir/` with Hex
   publishing credentials.

```sh
cp ../../LICENSE LICENSE
mix deps.get --check-locked
mix hex.publish package
```

The workflow artifact includes the built tarball for inspection. Hex rebuilds
the package from the tagged checkout and generated release files when
publishing.
