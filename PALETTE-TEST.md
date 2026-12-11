# Experimental Command Palette

Based on the supplied PixelPerch 1.2.7 archive. Source only; not compiled on Windows by the author of this patch. No new dependencies. Original license retained.

## Test safely

1. Keep your original installation and its data intact. Quit via tray > Quit. For extra safety, copy the original data folder while the app is stopped (Settings > Data & about locates it; Store data has a separate location). Do not uninstall.
2. Install Rust (MSVC) and Visual Studio Build Tools with Desktop development with C++ and Windows SDK. Open a PowerShell window in this source folder.
3. Run `cargo check --locked`, `cargo test --locked search::`, then `powershell -NoProfile -ExecutionPolicy Bypass -File .\Start-Palette-Test.ps1`. The execution-policy flag applies only to this PowerShell process. Inspect the script before running.
4. Script builds release, puts executable in palette-test with its own data, creates a marker to skip autostart writes, and starts the app without installing. Default test config disables dock and automatic update checks. Do not enable dock, install notifications, or manually install updates while testing. Do not run both copies together; the project uses one mutex.
5. Alt+Space: try normal app search, `>` (list), `> notes`, `> calendar`, `> clipboard`, `> calc 125 * 36` (Enter copies 4500), `> calc 1 / 0` (no result), `> unknown-xyz` (no results or web fallback). Disabled panels cannot open. Calculator supports two finite numbers with spaces around one of + - * /. No arbitrary shell execution. New commands are not saved in search history. The command hint is English in this MVP.
6. To roll back: Quit the test copy via tray, start original via Start menu or its original exe. If the test copy hangs, end only the test process in Task Manager after checking its path. With dock disabled, Windows taskbar should remain unchanged. If taskbar is missing, restart Windows Explorer from Task Manager or sign out/in. Do not delete the original data. Delete the test folder only when you no longer need its data.

## Longer-term use

Use the test copy manually until Windows tests pass. For an installed non-Store copy, back up the entire installation directory and data before any executable replacement; exit both copies and retain the original executable. Do not replace Store/MSIX files. Keep auto-updates off in a custom installation to avoid replacing your fork. No installer or signing is included. The fork does not change data formats. If restoring a backup of data, preserve newer user data separately first.

## Scope

Adds command registry, result target, routing to enabled panels, calculator copy action, command-only search mode, and startup isolation marker. To-do, note creation, timer commands and arbitrary user scripts are not included; the supplied archive has no To-do module. Windows build, UI and runtime tests still required. Test mode is not a sandbox: ordinary application functions can still interact with Windows and clipboard.
