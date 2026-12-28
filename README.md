# Keyforge

Keyforge manages Windows shortcuts for launching programs and controlling volume. Double-click its tray icon or select **Open app** to manage shortcuts. Closing the window keeps the app running; use **Exit** in the tray menu to quit.

## Build

Install Rust from https://rustup.rs/, then open PowerShell in this folder:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\setup-windows.ps1 -InstallBuildTools -Build
```

The setup script installs Visual Studio C++ Build Tools through winget if needed. You can also use a Visual Studio Developer PowerShell and run `cargo run` or `cargo build --release`.

The main window has a fixed normal size and can be maximized. Keyforge uses the upstream eframe release with its OpenGL renderer. The old `vendor/eframe` copy is no longer used by the build.

## Settings and backups

Settings are saved in `%APPDATA%\Keyforge\macros.json`. The app creates defaults on first launch and preserves existing settings on upgrade. Create, edit, delete, and enable shortcuts in the settings window. **Test action** executes the action directly; press the shortcut itself to check its registration.

Use the column headings to sort the table; select the same heading again to reverse the sort order. Use **Open config folder** to open the folder containing the settings and tray icon in Windows Explorer.

In **Extra features**, select **Choose tray image** to pick a JPG or PNG file. Keyforge fits it into a transparent 64 × 64 square, saves the result as `%APPDATA%\Keyforge\tray-icon.ico`, and uses it for the tray icon. The image is stored separately from macro backups. Cargo must download the image dependencies when building for the first time.

Use **Backup / restore** in **Extra features** to write a JSON backup to a path you choose, or restore a backup and replace the current mappings. Creating a backup will not overwrite an existing file. Make a backup before restoring. Relative paths are resolved from the app's working directory.

**Extra features** contains an optional Power mouse feature. When enabled it sends a movement and then a return movement roughly a quarter second later, at the configured interval, including while the app is in the tray. The distance is configurable; actual cursor displacement can depend on Windows mouse settings. The first movement occurs after the selected interval. Its settings are saved with the configuration. Windows or managed policies may still lock the PC or turn off the display. Use **Exit app** in the main window to quit; the window's X hides it in the tray.

A green dot on the tray icon indicates Power mouse is enabled. It is drawn over a copy of the icon; the saved icon and the window/taskbar icon remain unchanged.

Macro alerts close automatically after approximately three seconds; they can also be dismissed manually.

Shortcut recording recognizes AltGr as Ctrl+Alt, the combination Windows reports for AltGr on supported keyboard layouts. Windows cannot distinguish these combinations when registering a hotkey, so they can conflict.

Launch actions have an optional starting folder. If it is blank, `cmd.exe`, `powershell.exe`, and `pwsh.exe` start in `%USERPROFILE%`; other programs inherit the app's working directory. Enter an executable path or choose one with Browse. Arguments can be typed using Windows command-line syntax, or a file path can be added with Choose argument file. Quote paths containing spaces. Arguments are passed directly to the program, not interpreted by a shell.

Enable **Focus an existing window before launching** on a launch macro to bring a visible window for the selected executable forward, restoring it if minimized. If no matching window is found, the program is launched. Arguments and the starting folder apply only to new processes. Windows can prevent an application from taking focus, and windows owned by an inaccessible or different process may not be detected.

For programs that require elevation, enable **Run as administrator** in the launch macro. Windows will show its UAC consent or credentials prompt. This option starts a new elevated process instead of focusing an existing window. The program and its arguments are expanded before launch; Windows constructs the elevated process environment. Built-in system actions do not automatically request elevation.

Each launch uses the current Windows user and system environment, including PATH. Program paths, arguments, and starting folders can use `%VARIABLE%` references. If an executable name is not on PATH, Keyforge also checks Windows App Paths, where programs such as Edge can be registered. Shell-specific variables set only in a terminal session are not part of this shared Windows environment. The **Open environment variables editor** action opens the Windows editor; modifying system-wide settings can require administrator privileges.

## Terminal profiles and DOSKEY aliases

Use **Terminal profiles** in **Extra features** to configure executable paths, command templates, and the DOSKEY alias file. Each template must contain `{command}`, which is replaced with the command when the profile is applied. The included profiles are examples; check the executable paths and shell syntax on your system. Profile changes affect macros when you apply the profile again; existing macros keep their stored program and arguments.

In a launch macro, enter a command or choose **Browse DOSKEY aliases**, select an alias, select a CMD-compatible terminal profile and click **Apply terminal profile**. Review the resulting program and arguments before saving or testing. `$T`, `$G`, `$L`, `$B`, and `$$` are translated to CMD operators. Positional parameters such as `$1` and `$*` require manual editing, and aliases that call other DOSKEY aliases may need those commands expanded manually. DOSKEY aliases are for CMD; they do not automatically become Bash aliases. The default alias file is `%USERPROFILE%\aliases.macros`.

Terminal profiles and the alias file path are stored alongside macros in `macros.json` and included in new backups. Older array-only configurations and backups can still be opened; they receive the default profiles. Restoring an older backup replaces current profiles with those defaults.

## Scroll Lock and old shortcuts

A macro can be set to run only while Scroll Lock is on. The app checks Scroll Lock roughly every 100 milliseconds and registers those shortcuts only while it is on. Other applications can still hold a conflicting shortcut; check the registration column. There can be a short delay after toggling Scroll Lock.


The starter set covers browser launches, volume controls, Ctrl+Alt+T, and Scroll Lock F1–F3. You can configure actions for volume up and down, mute, an adjustable percentage point volume change, emptying the Recycle Bin, ejecting an optical drive, and safely removing a hotplug device. Select a detected drive or device in the macro editor; the refresh button updates the list. The device list includes devices Windows reports as removable or ejectable. Windows can refuse a safe removal, for example when a device is in use. Testing a device removal actually requests removal. Emptying the Recycle Bin uses Windows' confirmation dialog; testing that action invokes the dialog too. Older two-step volume actions are converted to the corresponding default volume action when loaded. AltGr media shortcuts, Scroll Lock F5 and F9, and activation of already running browser windows are not yet reproduced. The hotkey parser supports letters, F1–F12, Escape, Space, Tab, and Delete. Registration errors appear in the settings window; a registered shortcut may still be intercepted by Windows.
