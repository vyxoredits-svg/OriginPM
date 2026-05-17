# Installing OriginPM

OriginPM relies on a standard Rust toolchain (to build the compiler) and Clang (to assemble and link native executables).

---

## 1. System Requirements

* **Rust:** Stable Toolchain (`rustc 1.70+` recommended).
* **Linker:** `clang` (LLVM compiler suite) must be available on your system `PATH`.

---

## 2. Platform Setup Guides

### A. Windows Installation
Install the required dependencies using the standard Windows Package Manager:

```powershell
# Install Rust
winget install Rust.Rustup

# Install Clang Compiler
winget install LLVM.LLVM
```

Ensure `clang` is in your environment variables `PATH` by restarting your terminal and executing:
```powershell
clang --version
```

### B. macOS Installation
Install Xcode Command Line Tools to obtain the Clang compiler toolchain:

```bash
xcode-select --install
```

### C. Linux Installation (Debian/Ubuntu)
Install Clang and Rust using your standard package manager:

```bash
sudo apt update
sudo apt install clang llvm curl -y
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
