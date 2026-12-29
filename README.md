# tesseract-sys

[![crates.io](https://img.shields.io/crates/v/tesseract-sys.svg)](https://crates.io/crates/tesseract-sys)
[![docs.rs](https://docs.rs/tesseract-sys/badge.svg)](https://docs.rs/tesseract-sys)
[![CI](https://github.com/ccouzens/tesseract-sys/actions/workflows/rust.yml/badge.svg)](https://github.com/ccouzens/tesseract-sys/actions/workflows/rust.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Raw Rust FFI bindings for the system [Tesseract OCR](https://github.com/tesseract-ocr/tesseract) C API (`links = "tesseract"`), generated with `bindgen` and reusing Leptonica types from [`leptonica-sys`](https://crates.io/crates/leptonica-sys). Requires Tesseract `4.1.0` or newer.

For a safe, thin Rust wrapper over these bindings, use [`tesseract-plumbing`](https://crates.io/crates/tesseract-plumbing).

## Ecosystem

Part of a minimal, layered set of system-linked Rust bindings for Leptonica and Tesseract:

```
leptonica-sys ──┬──► leptonica-plumbing
                │              │
                └──► tesseract-sys ──► tesseract-plumbing
```

- **Rust edition:** 2024 (MSRV `1.85`)
- **Build model:** Links against system Tesseract and Leptonica via `pkg-config` (Unix) or `vcpkg` (Windows); no build-time downloads
- **CI:** Tested on Ubuntu (`x86_64` and `arm64`), Arch Linux, macOS (`arm64`), Windows (`x64` `vcpkg` dynamic and static), and FreeBSD 14, with Valgrind leak checks on `ubuntu-x86_64`

## Building

This crate links to the C libraries [Leptonica](https://github.com/danbloomberg/leptonica) and Tesseract, and uses `bindgen` (`libclang`) to generate bindings.

### Linux

On Ubuntu / Debian and derivatives:

```bash
sudo apt-get install libleptonica-dev libtesseract-dev clang libclang-dev pkg-config tesseract-ocr-eng
```

On Fedora:

```bash
sudo dnf install leptonica-devel tesseract-devel clang pkgconf tesseract-langpack-eng
```

On Arch Linux:

```bash
sudo pacman -S leptonica tesseract tesseract-data-eng clang pkgconf
```

*(If you installed Tesseract or Leptonica to a custom prefix, set `PKG_CONFIG_PATH=/path-to-lib/pkgconfig`.)*

### macOS (Homebrew)

```bash
brew install tesseract leptonica pkg-config
```

### FreeBSD

```bash
pkg install pkgconf llvm leptonica tesseract tesseract-data
```

### Android (Termux)

```bash
pkg install libclang leptonica-dev tesseract-dev
```

### Windows

On Windows, this library uses Microsoft's [vcpkg](https://github.com/microsoft/vcpkg) to provide Tesseract.

Please install [vcpkg](https://github.com/microsoft/vcpkg) and **set up user-wide integration** (`vcpkg integrate install`) or the [`vcpkg` crate](https://crates.io/crates/vcpkg) won't be able to find the library.

```cmd
REM from the vcpkg directory

REM 32 bit
.\vcpkg install tesseract:x86-windows

REM 64 bit (dynamic)
.\vcpkg install tesseract:x64-windows

REM 64 bit (static)
.\vcpkg install tesseract:x64-windows-static
```

For dynamic linking:

```cmd
SET VCPKGRS_DYNAMIC=true
```

For statically linked libraries (automatically links `User32`, `Crypt32`, `Advapi32`, `XmlLite`, `Secur32`, and `Iphlpapi`):

```cmd
SET RUSTFLAGS=-Ctarget-feature=+crt-static
```

To run the tests, download the [English trained data](https://github.com/tesseract-ocr/tessdata/raw/main/eng.traineddata) to a directory and set:

```cmd
SET TESSDATA_PREFIX=.
```

If you prefer to compile Tesseract yourself (for example, when using `clang-cl.exe`), set `TESSERACT_INCLUDE_PATHS`, `TESSERACT_LINK_PATHS`, and `TESSERACT_LINK_LIBS`:

```cmd
set TESSERACT_INCLUDE_PATHS=D:\tesseract\build\include
set TESSERACT_LINK_PATHS=D:\tesseract\build\lib
set TESSERACT_LINK_LIBS=tesseract41
```
