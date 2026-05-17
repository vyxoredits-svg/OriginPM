/// Provides platform target-triple configurations and metadata layouts for standard LLVM lowerings.
pub struct LlvmTarget;

impl LlvmTarget {
    /// Generates visual target headers for standard Windows x86_64 architectures.
    pub fn get_layout_header() -> String {
        let mut header = String::new();
        header.push_str("target datalayout = \"e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128\"\n");
        
        #[cfg(target_os = "windows")]
        header.push_str("target triple = \"x86_64-pc-windows-msvc\"\n");
        
        #[cfg(target_os = "macos")]
        header.push_str("target triple = \"x86_64-apple-macosx10.15.0\"\n");
        
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        header.push_str("target triple = \"x86_64-unknown-linux-gnu\"\n");
        
        header
    }
}
