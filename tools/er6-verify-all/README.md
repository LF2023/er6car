# er6-verify-all

Run the twelve ER6 offline regression suites sequentially from Windows PowerShell 5.1. No external PowerShell modules or installation steps are required. Use a trusted local checkout. Each selected script runs with your user privileges in its own directory and process. The runner does not sandbox child scripts.

## Usage

From this directory in Windows PowerShell 5.1:

```powershell
.\Invoke-Er6VerifyAll.ps1 -List
.\Invoke-Er6VerifyAll.ps1 -JsonOut .\results.json
.\Invoke-Er6VerifyAll.ps1 -Root C:\WebDAV\ER6-AliOS -SkipWsl
.\Invoke-Er6VerifyAll.ps1 -Only er6-ops,er6-docs-site
.\Test-Er6VerifyAllOffline.ps1
```

For CI, use `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File .\Invoke-Er6VerifyAll.ps1 -Only er6-ops,er6-docs-site`. Pass the comma-separated names as one argument with `-File`. The filter is case-insensitive, ignores duplicates and preserves registry order.

`-Root` defaults to the parent of this directory. `-List` shows names, kinds and relative paths without starting children or requiring installed suites. With `-JsonOut` it writes a catalog containing a `suites` array of name, kind and path.

| Order | Suite | Kind |
| --- | --- | --- |
| 1 | er6-ops | ps1 |
| 2 | er6-wired-service | ps1 |
| 3 | er6-diag-bundle | ps1 |
| 4 | er6-release-kit | ps1 |
| 5 | er6-docs-site | ps1 |
| 6 | er6-carplay-service | ps1 |
| 7 | p2.8-e2e-suite | wsl-py |
| 8 | er6-wired-e2e | wsl-ps1 |
| 9 | er6-carplay-e2e | wsl-ps1 |
| 10 | er6-h264-probe | wsl-arm |
| 11 | er6-sw-keys | wsl-arm |
| 12 | er6-preflight | wsl-arm |

For the last six suites, prepare the default WSL distribution with Python 3, the suite-specific ARM tools, libraries and build artifacts. The Python entry uses `wsl.exe --exec python3 -B` with the drive mapped under `/mnt`. Both WSL PowerShell wrappers launch through Windows PowerShell. The `wsl-arm` entries invoke `wsl.exe --exec qemu-arm-static` with the ARMv7 sysroot loader to run each binary's offline `--selftest`. `-SkipWsl` skips all six before checking their files. The first six retain their own prerequisites.

## Results

The console shows a table and totals. Supply a writable local report path in an existing directory. The runner overwrites that file with UTF-8 JSON without a BOM. The field order and suite order are fixed. Durations and child diagnostics vary per run.

Run reports contain `passed`, `failed`, `skipped`, `total` and `suites`. Each row has `name`, `kind`, `status`, `duration_ms`, `exit_code` and `summary`. A missing entry counts as a failure. Skipped and missing entries have zero duration and a null exit code. Launch failures also have a null exit code. A failed child does not stop later suites.

| Exit | Meaning |
| --- | --- |
| 0 | List succeeded, or at least one suite passed and none failed |
| 1 | FAIL, MISSING or all selected suites SKIPPED |
| 2 | Invalid arguments, unknown suite or report path/write error |

Child output stays off the console. The summary takes up to three nonempty lines and 320 characters from stdout followed by stderr. It masks MAC and VIN patterns and suppresses lines with serial or credential labels. Review reports before sharing as unlabeled secrets may be unrecognizable.

## Offline scope

The self-test parses all local PowerShell scripts and uses temporary mock suites with synthetic output. It needs neither WSL nor hardware. It removes the mock tree in a finally block. The delivered suites exercise local fixtures and offline binaries only. Passing results do not establish device or vehicle compatibility.

MIT licensed. See [LICENSE](LICENSE).
