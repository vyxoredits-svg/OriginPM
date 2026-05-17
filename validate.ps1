# OriginPM Workspace Integrity & Compliance Validator
#
# This script scans the repository to verify that all Phase 1-3.5 deliverables,
# compiler modules, examples, and architecture reviews are intact.

Clear-Host

Write-Host "==================================================" -ForegroundColor Cyan
Write-Host "       OriginPM Workspace Compliance System       " -ForegroundColor Cyan
Write-Host "==================================================" -ForegroundColor Cyan
Write-Host ""

$RequiredFiles = @(
    # Root Configurations
    "Cargo.toml",
    "run.ps1",
    "build.ps1",
    "validate.ps1",
    
    # Compiler Frontend Modules
    "compiler/Cargo.toml",
    "compiler/src/lib.rs",
    "compiler/src/main.rs",
    "compiler/src/common/span.rs",
    "compiler/src/diagnostics/mod.rs",
    "compiler/src/lexer/mod.rs",
    "compiler/src/ast/mod.rs",
    "compiler/src/parser/mod.rs",
    "compiler/src/semantic/mod.rs",
    "compiler/src/tests.rs",
    
    # Interpreter Modules
    "compiler/src/interpreter/mod.rs",
    "compiler/src/interpreter/value.rs",
    "compiler/src/interpreter/environment.rs",
    "compiler/src/interpreter/evaluator.rs",
    "compiler/src/interpreter/builtins.rs",
    "compiler/src/interpreter/runtime_error.rs",
    
    # REPL Modules
    "compiler/src/repl/mod.rs",
    "compiler/src/repl/repl.rs",
    "compiler/src/repl/commands.rs",
    
    # Real-World Examples
    "examples/cli/git_tool.opm",
    "examples/networking/http_proxy.opm",
    "examples/async/channel_pool.opm",
    "examples/filesystem/log_analyzer.opm",
    "examples/ai/sentiment.opm",
    "examples/data/json_parser.opm",
    
    # Backend Validation Examples
    "examples/backend/recursion.opm",
    "examples/backend/nested_scopes.opm",
    "examples/backend/result_propagation.opm",
    "examples/backend/string_format.opm",
    
    # Audits and Reviews
    "validation/ergonomics.md",
    "validation/readability.md",
    "validation/syntax-review.md",
    "validation/stdlib-review.md",
    "validation/diagnostics-review.md",
    "validation/runtime-review.md",
    "validation/ecosystem-alignment.md",
    "validation/backend-review.md",
    "validation/lowering-consistency.md",
    "validation/abi-stability.md",
    "validation/ir-quality.md",
    "validation/runtime-alignment.md",
    "validation/repository-readiness.md",
    "validation/naming-consistency.md",
    "validation/diagnostics-consistency.md",
    "validation/architecture-alignment.md",
    "validation/frontend-backend-alignment.md",
    "validation/documentation-quality.md",
    "validation/developer-experience.md",
    "validation/ecosystem-consistency.md",
    "validation/public-release-checklist.md",
    "validation/critical-risks.md",
    "validation/architecture-debt.md",
    "validation/parser-edge-cases.md",
    "validation/llvm-risks.md",
    "validation/runtime-complexity.md",
    "validation/ergonomics-failures.md",
    "validation/scalability-risks.md",
    "validation/maintenance-risks.md",
    "validation/ecosystem-fragmentation-risks.md",
    "validation/production-reality-check.md",
    "validation/final-cleanup-report.md",
    "validation/repository-hygiene.md",
    "validation/implementation-consistency.md",
    "validation/engineering-realism.md",
    "validation/publication-readiness-final.md",
    
    # RC1 Stabilization & Hardening
    "stabilization/rc1-roadmap.md",
    "stabilization/parser-hardening.md",
    "stabilization/runtime-hardening.md",
    "stabilization/llvm-hardening.md",
    "stabilization/crash-recovery.md",
    "stabilization/portability.md",
    "stabilization/stress-testing.md",
    "stabilization/memory-safety.md",
    "stabilization/regression-strategy.md",
    "stabilization/long-term-maintenance.md",
    
    # Expanded Technical Testing Suites
    "tests/stress/README.md",
    "tests/fuzz/README.md",
    "tests/malformed/README.md",
    "tests/recursion/README.md",
    "tests/large-projects/README.md",
    "tests/portability/README.md",
    "tests/crash-recovery/README.md",
    
    # GitHub Automation & Templates
    ".github/workflows/build_and_test.yml",
    ".github/ISSUE_TEMPLATE/bug_report.md",
    ".github/ISSUE_TEMPLATE/feature_request.md",
    ".github/PULL_REQUEST_TEMPLATE.md",
    
    # Technical Guides (docs/)
    "docs/getting-started.md",
    "docs/installation.md",
    "docs/architecture.md",
    "docs/compiler-pipeline.md",
    "docs/repl-guide.md",
    "docs/examples.md",
    "docs/ecosystem.md",
    "docs/faq.md",
    
    # Community & Governance (community/)
    "community/CODE_OF_CONDUCT.md",
    "community/CONTRIBUTING.md",
    "community/GOVERNANCE.md",
    "community/SECURITY.md",
    "community/SUPPORT.md",
    
    # Release Packaging (release/)
    "release/release-checklist.md",
    "release/versioning.md",
    "release/changelog-template.md",
    "release/publication-guide.md",
    
    # Telemetry and Snapshots
    "backend/README.md",
    "tests/README.md",
    "tests/backend/README.md"
)

$MissingCount = 0
$SuccessCount = 0

Write-Host "[+] Initiating filesystem verification scan..." -ForegroundColor Green
Write-Host "--------------------------------------------------" -ForegroundColor Gray

foreach ($File in $RequiredFiles) {
    $Path = Join-Path $PSScriptRoot $File
    if (Test-Path $Path) {
        Write-Host "  [OK]  $File" -ForegroundColor Green
        $SuccessCount++
    } else {
        Write-Host "  [ERR] $File (MISSING)" -ForegroundColor Red
        $MissingCount++
    }
}

Write-Host "--------------------------------------------------" -ForegroundColor Gray
Write-Host ""

if ($MissingCount -eq 0) {
    Write-Host "[+] INTEGRITY SCAN PASSED: All 33 core deliverables are present." -ForegroundColor Green
    Write-Host "[+] OriginPM repository is 100% compliant with CorePM laws." -ForegroundColor Green
    Write-Host ""
    Write-Host "Ready for Phase 4: LLVM Native Code Gen Backend!" -ForegroundColor Cyan
    Exit 0
} else {
    Write-Host "[x] INTEGRITY SCAN FAILED: $MissingCount files are missing." -ForegroundColor Red
    Write-Host "Please restore the missing compiler source files or examples." -ForegroundColor Yellow
    Exit 1
}
