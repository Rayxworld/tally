# Tally Android Port

## Product decision

Tally is completely free. There are no paid plans, subscriptions, premium feature gates, or monetized limits. Android and Windows users receive the complete supported feature set for their platform.

## Repository architecture (verified)

- The shared Rust organizer engine is the root crate in `src/`; it is not currently a Tauri crate.
- The desktop application is a React/Vite frontend in `desktop-ui/` hosted by a Tauri v2 shell in `desktop-ui/src-tauri/`.
- The Tauri shell currently assumes desktop filesystem paths in its commands. Examples include `list_directory`, `get_special_locations`, `get_file_preview`, `create_directory`, `rename_path`, `delete_path`, and the core sweep/undo commands.
- The root Rust engine uses `std::fs`, `std::path::PathBuf`, and native filesystem paths throughout planning, hashing, moving, and undo.
- The current Tauri bundle embeds `target/release/tally.exe` as a Windows resource, targets NSIS, and configures Windows updater behavior. These settings must become platform-conditional before Android packaging.
- The Android CSS work is only a responsive-layout foundation. It is not an Android implementation.

## Android storage constraint

Android's Storage Access Framework (SAF) grants access to user-selected document trees through content URIs and persisted URI permissions. A content URI is not a normal filesystem path. Treating it as a `PathBuf`, or relying on broad legacy storage permissions, would make core operations unreliable and could bypass the intended user-consent model.

Tauri's standard filesystem plugin is restricted to application-specific directories on Android by default. The mobile integration should therefore use a dedicated native Kotlin bridge for SAF rather than assume `std::fs` can operate on arbitrary user-selected shared-storage documents.

## Required architecture

Do not attempt a sweeping rewrite of the organizer before defining the boundary. Split the port into two independently testable layers:

1. **Desktop command isolation.** Move Windows-only shell operations, drive enumeration, launch-folder handling, file-manager reveal, tray/watch behavior, updater setup, and the embedded `tally.exe` resource behind desktop target/configuration gates. Keep existing Windows behavior intact.
2. **Storage contract.** Introduce opaque, serializable storage references and a storage interface for listing children, metadata, reading bytes for hashing/preview, creating folders, collision-safe move/rename, existence checks, and safe deletion. A native-path adapter must preserve Windows semantics.
3. **SAF bridge.** Add a Tauri Android plugin in Kotlin that opens the system document-tree picker, persists read/write URI grants, enumerates document IDs, reads metadata and streams, creates folders, and attempts provider-supported move/rename operations. Never convert content URIs into fake filesystem paths.
4. **Engine integration.** Migrate planning, duplicate detection, execution, and undo in small steps to the storage contract. The current `Config`, `KnownDirs`, `PlannedAction`, `ApprovedAction`, and ledger types are path-based; replace or version these representations carefully so old Windows configuration and history remain readable.
5. **App-private state.** Store configuration, transaction history, and app state under Tally's private application data. Store persisted SAF tree grants and stable document references separately from user-facing labels.
6. **Mobile command/UI surface.** Provide Android-specific commands for selected folders, SAF-backed browsing, preview, explicit approval, progress, and history. Do not expose Windows drive, tray, shell, or updater controls on Android.

## Android-first user experience

- Home: selected folders, recent activity, and a clear organize action.
- Folder access: choose a folder through the Android system picker and show the granted folder.
- Preview: show proposed moves, duplicates, skips, and warnings before any mutation.
- Approval: require an explicit user action before moving files.
- Progress: show operation progress and report partial failures without hiding them.
- History: list completed transactions and provide safe undo where the provider still permits the required operations.
- Settings: rules, protected names/extensions, minimum file age, and appearance.

## Safety and compatibility requirements

- Never move, overwrite, or delete files during preview.
- Never silently broaden access beyond folders explicitly selected by the user.
- Never assume a document provider supports every rename or move operation; handle unsupported operations and report them.
- Avoid destructive fallback behavior. If a move cannot be completed safely, leave the source intact and record the failure.
- A cross-provider move must copy, verify the copied bytes, and only then remove the source. If verification or source deletion fails, preserve recoverable data and report the partial result.
- Keep Windows behavior and release artifacts working throughout the Android port.
- Do not claim undo is guaranteed when an external document provider has revoked access or no longer exposes the relevant document.

## Milestones and acceptance criteria

### 1. Desktop isolation and storage contract
- Add target-specific configuration for Windows-only bundle resources and plugins.
- Define storage references, metadata, error mapping, and the minimal storage interface.
- Add contract tests and preserve the current Windows adapter behavior.

### 2. Windows adapter migration
- Route existing planning and execution through the adapter in small, reviewable changes.
- Run the existing Rust test suite and add regression coverage for collisions, duplicates, protected paths, partial failures, and undo.
- Verify existing config files and transaction ledgers remain compatible.

### 3. Android SAF bridge
- Generate the Tauri Android project and add a native Kotlin bridge for folder selection, persisted permissions, listing, metadata, hashing reads, directory creation, move/rename, and deletion.
- Test permission persistence across app restarts and provider limitations.

### 4. Mobile interface
- Build the Android-first touch interface around preview, approval, progress, and history.
- Do not expose desktop-only controls that cannot work on Android.

### 5. Device validation
- Build a debug APK and install it on a physical Android device.
- Verify folder selection, relaunch permission persistence, preview safety, approved moves, duplicate handling, interrupted operations, and undo.
- Keep the Windows build and tests green.

## Current status

The branch now contains a responsive CSS foundation, the audited architecture plan, a first Rust storage contract, and build separation for the desktop GUI dependencies. The native filesystem adapter implements and tests listing, metadata, reading, directory creation, collision-safe moves, and deletion; the existing sweep/undo engine is not yet migrated to consume the contract. Android-specific Tauri configuration and CI jobs for the Android Rust target, core tests, and Windows regression tests have been added. The SAF Kotlin bridge, engine migration, Android-specific UI, generated Gradle project, APK, and device validation are not yet implemented. The next code change should begin with desktop isolation and a small storage-contract slice; do not label the app Android-ready until device tests pass.
