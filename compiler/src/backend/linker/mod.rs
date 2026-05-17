use std::process::Command;

/// Invokes standard system compilers (like Clang or GCC) to assemble textual LLVM IR into native executables.
pub fn link_executable(ir_path: &str, output_path: &str) -> Result<(), String> {
    // 1. Detect if clang is installed on host system
    let check_cmd = if cfg!(target_os = "windows") {
        Command::new("powershell")
            .args(&["-Command", "Get-Command clang -ErrorAction SilentlyContinue"])
            .output()
    } else {
        Command::new("which")
            .arg("clang")
            .output()
    };

    let has_clang = match check_cmd {
        Ok(out) => !out.stdout.is_empty(),
        Err(_) => false,
    };

    if !has_clang {
        return Err(
            "C-linker compiler toolchain 'clang' is missing on host environment.\n\n\
            Actionable Remediation:\n\
            1. Install Clang to compile LLVM IR (.ll) into native binaries:\n\
               - Windows: run 'winget install LLVM.LLVM' or install Visual Studio build tools.\n\
               - macOS: run 'xcode-select --install'.\n\
               - Linux: run 'sudo apt install clang'.\n\
            2. The generated IR assembly has been successfully written to disk for manual linking.".to_string()
        );
    }

    // 2. Invoke clang directly on the IR file
    let output = Command::new("clang")
        .args(&["-Wno-override-module", "-o", output_path, ir_path])
        .output();

    match output {
        Ok(out) => {
            if out.status.success() {
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr);
                Err(format!("Clang linker link failure:\n{}", stderr))
            }
        }
        Err(err) => Err(format!("Failed to spawn clang process: {}", err)),
    }
}
