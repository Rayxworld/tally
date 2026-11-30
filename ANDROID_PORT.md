# Tally Android Port

## Product decision

Tally is completely free. There are no paid plans, subscriptions, premium feature gates, or monetized limits. Android and Windows users receive the complete supported feature set for their platform.

## Current architecture findings

- The shared Rust engine is at the repository root in `src/`.
- The engine uses `std::fs`, `std::path::PathBuf`, and native filesystem paths throughout planning, duplicate detection, moving, and undo.
- The desktop interface lives in `desktop-ui/`.
- The existing Android mobile CSS work is only a responsive-layout foundation. It is not an Android implementation.

## Android storage constraint

Android's Storage Access Framework (SAF) grants access to user-selected document trees through content URIs and persisted URI permissions. A content URI is not a normal filesystem path. Treating it as a `PathBuf`, or relying on broad legacy storage permissions, would make core operations unreliable and could bypass the intended user-consent model.

## Target architecture

Introduce a storage boundary before connecting the current engine to Android:

1. Define a storage interface around the operations the organizer actually needs: enumerate children, inspect metadata, read file bytes for hashing/preview, create directories, move/rename, delete, and test existence.
2. Keep a native filesystem adapter for Windows. Preserve its current behavior and regression-test it before changing the execution path.
3. Implement an Android adapter backed by SAF. The Android layer must request a folder from the user, persist the returned tree permission, enumerate document IDs, and perform operations through Android document APIs.
4. Store Tally's configuration, transaction ledger, and app state in app-private storage. Store durable references to selected SAF trees separately from transient display labels.
5. Make planning and execution consume storage operations rather than assuming every item has a native path. Use opaque, serializable storage references for Android items.
6. Keep preview, explicit approval, collision-safe naming, duplicate hashing, and undo semantics consistent across adapters.

## Android-first user experience

The mobile workflow should be designed for touch rather than squeezed into the desktop layout:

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
- Never assume a provider supports every rename or move operation; handle unsupported operations and report them.
- Avoid destructive fallback behavior. If a move cannot be completed safely, leave the source intact and record the failure.
- Keep Windows behavior and release artifacts working throughout the Android port.
- Do not claim undo is guaranteed when an external document provider has revoked access or no longer exposes the relevant document.

## Milestones and acceptance criteria

### 1. Storage contract
- Define storage references and the minimal storage interface.
- Add tests for path/reference handling and error mapping.
- Keep the existing Windows adapter behavior unchanged.

### 2. Windows adapter migration
- Route existing planning and execution through the adapter.
- Run the existing Rust test suite and add regression coverage for collisions, duplicates, protected paths, partial failures, and undo.

### 3. Android SAF bridge
- Add the Android target and a native Kotlin bridge for folder selection, persisted permissions, listing, metadata, hashing reads, directory creation, move/rename, and deletion.
- Test permission persistence across app restarts and provider limitations.

### 4. Mobile interface
- Build the Android-first touch interface around preview, approval, progress, and history.
- Do not expose desktop-only controls that cannot work on Android.

### 5. Device validation
- Build a debug APK and install it on a physical Android device.
- Verify folder selection, relaunch permission persistence, preview safety, approved moves, duplicate handling, interrupted operations, and undo.
- Keep the Windows build and tests green.

## Current status

The repository has a responsive CSS foundation on `feat/android-mobile-foundation`. The storage abstraction, SAF bridge, Android-specific UI, APK, and device validation are not yet implemented.