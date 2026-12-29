#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf, process::Command};
use tray_icon::{
    menu::{Menu, MenuItem},
    TrayIcon, TrayIconBuilder,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Action {
    Launch,
    #[serde(alias = "volume_up_two_steps")]
    VolumeUp,
    #[serde(alias = "volume_down_two_steps")]
    VolumeDown,
    Mute,
    VolumeIncreaseFivePercent,
    VolumeDecreaseFivePercent,
    EmptyRecycleBin,
    EjectDrive,
    SafelyRemoveDevice,
    EnvironmentVariables,
    ShutdownMenu,
    ToggleCursorMover,
    EnableCursorMover,
    DisableCursorMover,
}
// Paint simple symbols rather than depending on a particular icon font.
fn colored_icon_button(ui: &mut egui::Ui, label: &str, save: bool) -> egui::Response {
    let color = if save {
        egui::Color32::from_rgb(35, 125, 68)
    } else {
        egui::Color32::from_rgb(170, 45, 50)
    };
    let response = ui.add(
        egui::Button::new(egui::RichText::new(format!("     {label}")).color(egui::Color32::WHITE))
            .fill(color),
    );
    let p = response.rect.left_center() + egui::vec2(12.0, 0.0);
    let stroke = egui::Stroke::new(1.6_f32, egui::Color32::WHITE);
    if save {
        ui.painter().rect_stroke(
            egui::Rect::from_center_size(p, egui::vec2(11.0, 12.0)),
            1.0,
            stroke,
            egui::StrokeKind::Inside,
        );
        ui.painter().line_segment(
            [p + egui::vec2(-3.0, -5.0), p + egui::vec2(-3.0, -1.0)],
            stroke,
        );
        ui.painter().line_segment(
            [p + egui::vec2(3.0, -5.0), p + egui::vec2(3.0, -1.0)],
            stroke,
        );
        ui.painter().line_segment(
            [p + egui::vec2(-3.0, 2.0), p + egui::vec2(3.0, 2.0)],
            stroke,
        );
    } else {
        ui.painter().line_segment(
            [p + egui::vec2(-4.0, -4.0), p + egui::vec2(4.0, 4.0)],
            stroke,
        );
        ui.painter().line_segment(
            [p + egui::vec2(-4.0, 4.0), p + egui::vec2(4.0, -4.0)],
            stroke,
        );
    }
    response
}

fn action_label(action: &Action, percent: u8, feature_name: &str) -> String {
    match action {
        Action::Launch => "Launch program".into(),
        Action::VolumeUp => "Volume up".into(),
        Action::VolumeDown => "Volume down".into(),
        Action::Mute => "Mute".into(),
        Action::VolumeIncreaseFivePercent => format!("Volume +{}%", percent.clamp(1, 100)),
        Action::VolumeDecreaseFivePercent => format!("Volume -{}%", percent.clamp(1, 100)),
        Action::EmptyRecycleBin => "Empty Recycle Bin".into(),
        Action::EjectDrive => "Eject optical drive".into(),
        Action::SafelyRemoveDevice => "Safely remove device".into(),
        Action::EnvironmentVariables => "Environment variables editor".into(),
        Action::ShutdownMenu => "Open shutdown menu".into(),
        Action::ToggleCursorMover => format!("Toggle {feature_name}"),
        Action::EnableCursorMover => format!("Turn {feature_name} on"),
        Action::DisableCursorMover => format!("Turn {feature_name} off"),
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Macro {
    name: String,
    key: String,
    modifiers: Vec<String>,
    action: Action,
    target: String,
    enabled: bool,
    #[serde(default)]
    scroll_lock: bool,
    #[serde(default = "default_volume_percent")]
    volume_percent: u8,
    #[serde(default)]
    working_directory: String,
    #[serde(default)]
    arguments: String,
    #[serde(default)]
    focus_existing: bool,
    #[serde(default)]
    run_as_admin: bool,
    #[serde(default)]
    alert_enabled: bool,
    #[serde(default)]
    alert_message: String,
    #[serde(default)]
    error_alert_message: String,
}
fn default_volume_percent() -> u8 {
    5
}

fn defaults() -> Vec<Macro> {
    vec![
        Macro {
            name: "Open Firefox".into(),
            key: "F2".into(),
            modifiers: vec!["Win".into()],
            action: Action::Launch,
            target: "firefox.exe".into(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        },
        Macro {
            name: "Open Chrome".into(),
            key: "F3".into(),
            modifiers: vec!["Win".into()],
            action: Action::Launch,
            target: "chrome.exe".into(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        },
        Macro {
            name: "Open Edge".into(),
            key: "F4".into(),
            modifiers: vec!["Win".into()],
            action: Action::Launch,
            target: "msedge.exe".into(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        },
        Macro {
            name: "Volume down".into(),
            key: "F11".into(),
            modifiers: vec!["RCtrl".into()],
            action: Action::VolumeDown,
            target: String::new(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        },
        Macro {
            name: "Volume up".into(),
            key: "F12".into(),
            modifiers: vec!["RCtrl".into()],
            action: Action::VolumeUp,
            target: String::new(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        },
        Macro {
            name: "Mute".into(),
            key: "F10".into(),
            modifiers: vec!["RCtrl".into()],
            action: Action::Mute,
            target: String::new(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        },
    ]
}
#[cfg(windows)]
fn scroll_lock_on() -> bool {
    use windows::Win32::{
        System::Threading::{AttachThreadInput, GetCurrentThreadId},
        UI::{
            Input::KeyboardAndMouse::{GetKeyState, VK_SCROLL},
            WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
        },
    };
    // GetKeyState follows the calling thread's input queue. Attach temporarily
    // to the foreground queue to observe toggles made while our window is hidden.
    unsafe {
        let current = GetCurrentThreadId();
        let foreground = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let attached = foreground != 0
            && foreground != current
            && AttachThreadInput(current, foreground, true).as_bool();
        let on = GetKeyState(VK_SCROLL.0 as i32) & 1 != 0;
        if attached {
            let _ = AttachThreadInput(current, foreground, false);
        }
        on
    }
}
#[cfg(not(windows))]
fn scroll_lock_on() -> bool {
    false
}

fn font_path() -> PathBuf {
    config_path().with_file_name("MesloLGMNerdFontMono-Regular.ttf")
}

fn cached_font() -> Option<Vec<u8>> {
    // Earlier versions stored a different Meslo Nerd Font under this name.
    // Prefer the Mono variant, but reuse the existing download when present.
    [
        font_path(),
        config_path().with_file_name("MesloLGS-NF-Regular.ttf"),
    ]
    .into_iter()
    .filter_map(|path| fs::read(path).ok())
    .find(|data| valid_font(data))
}

fn apply_meslo(ctx: &egui::Context, data: Vec<u8>) {
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("meslo".into(), egui::FontData::from_owned(data).into());
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "meslo".into());
    }
    ctx.set_fonts(fonts);
}

fn valid_font(data: &[u8]) -> bool {
    data.len() > 1024 && (data.starts_with(&[0, 1, 0, 0]) || data.starts_with(b"OTTO"))
}

fn start_font_download() -> std::sync::mpsc::Receiver<Result<Vec<u8>, String>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| -> Result<Vec<u8>, String> {
            let mut command = Command::new("curl.exe");
            command.args(["--fail", "--silent", "--show-error", "--location", "--max-time", "30", "https://raw.githubusercontent.com/ryanoasis/nerd-fonts/master/patched-fonts/Meslo/M/Regular/MesloLGMNerdFontMono-Regular.ttf"]);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000);
            }
            let output = command
                .output()
                .map_err(|e| format!("Font download failed: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "Font download failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
            if !valid_font(&output.stdout) {
                return Err("Downloaded font is invalid".into());
            }
            let path = font_path();
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(path, &output.stdout).map_err(|e| format!("Cannot save font: {e}"))?;
            Ok(output.stdout)
        })();
        let _ = sender.send(result);
    });
    receiver
}

fn tray_icon_path() -> PathBuf {
    config_path().with_file_name("tray-icon.ico")
}

fn window_icon(bytes: &[u8]) -> Result<egui::IconData, String> {
    let image = image::load_from_memory(bytes)
        .map_err(|error| format!("Cannot read icon: {error}"))?
        .to_rgba8();
    Ok(egui::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    })
}

fn initial_window_icon() -> egui::IconData {
    fs::read(tray_icon_path())
        .ok()
        .and_then(|bytes| window_icon(&bytes).ok())
        .unwrap_or_else(|| egui::IconData {
            width: 16,
            height: 16,
            rgba: vec![50, 110, 220, 255].repeat(16 * 16),
        })
}

// Draw the status dot on a copy; the saved icon and window icon stay intact.
fn tray_icon_with_status(enabled: bool) -> Result<tray_icon::Icon, String> {
    let mut image = image::open(tray_icon_path())
        .map(|image| {
            image
                .resize_exact(64, 64, image::imageops::FilterType::Lanczos3)
                .to_rgba8()
        })
        .unwrap_or_else(|_| image::RgbaImage::from_pixel(64, 64, image::Rgba([50, 110, 220, 255])));
    if enabled {
        for y in 42i32..64 {
            for x in 42i32..64 {
                let distance = (x - 53).pow(2) + (y - 53).pow(2);
                if distance <= 100 {
                    image.put_pixel(
                        x as u32,
                        y as u32,
                        image::Rgba(if distance <= 64 {
                            [34, 190, 90, 255]
                        } else {
                            [255, 255, 255, 255]
                        }),
                    );
                }
            }
        }
    }
    tray_icon::Icon::from_rgba(image.into_raw(), 64, 64).map_err(|error| error.to_string())
}

// Center the image on a transparent square without stretching it.
fn convert_tray_icon(path: &std::path::Path) -> Result<(tray_icon::Icon, Vec<u8>), String> {
    let source = image::open(path).map_err(|error| format!("Cannot open image: {error}"))?;
    let resized = source.thumbnail(64, 64).to_rgba8();
    let mut canvas = image::RgbaImage::new(64, 64);
    image::imageops::overlay(
        &mut canvas,
        &resized,
        ((64 - resized.width()) / 2).into(),
        ((64 - resized.height()) / 2).into(),
    );
    let icon = tray_icon::Icon::from_rgba(canvas.clone().into_raw(), 64, 64)
        .map_err(|error| error.to_string())?;
    let mut output = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(canvas)
        .write_to(&mut output, image::ImageFormat::Ico)
        .map_err(|error| format!("Cannot create icon: {error}"))?;
    Ok((icon, output.into_inner()))
}

#[cfg(windows)]
fn select_file(filter_text: &str) -> Result<Option<PathBuf>, String> {
    use windows::{
        core::{PCWSTR, PWSTR},
        Win32::UI::Controls::Dialogs::{
            CommDlgExtendedError, GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
            OFN_PATHMUSTEXIST, OPENFILENAMEW,
        },
    };
    let filter: Vec<u16> = filter_text.encode_utf16().collect();
    let mut file = vec![0u16; 32768];
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    unsafe {
        if GetOpenFileNameW(&mut dialog).as_bool() {
            let end = file.iter().position(|&c| c == 0).unwrap_or(file.len());
            use std::os::windows::ffi::OsStringExt;
            Ok(Some(PathBuf::from(std::ffi::OsString::from_wide(
                &file[..end],
            ))))
        } else {
            let error = CommDlgExtendedError();
            if error.0 == 0 {
                Ok(None)
            } else {
                Err(format!("File picker failed: {error:?}"))
            }
        }
    }
}
#[cfg(not(windows))]
fn select_file(_: &str) -> Result<Option<PathBuf>, String> {
    Err("The file picker requires Windows".into())
}

fn select_image() -> Result<Option<PathBuf>, String> {
    select_file("Image files (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0\0")
}
fn background_path(name: &str) -> PathBuf {
    config_path().with_file_name(format!("{name}-background.img"))
}

fn background_texture(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> Result<egui::TextureHandle, String> {
    let image = image::load_from_memory(bytes)
        .map_err(|error| format!("Cannot read image: {error}"))?
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Ok(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
        Default::default(),
    ))
}

fn choose_background(
    ctx: &egui::Context,
    name: &str,
) -> Result<Option<egui::TextureHandle>, String> {
    let Some(path) = select_image()? else {
        return Ok(None);
    };
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let texture = background_texture(ctx, name, &bytes)?;
    let destination = background_path(name);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(destination, bytes).map_err(|error| format!("Cannot save background: {error}"))?;
    Ok(Some(texture))
}
fn select_program() -> Result<Option<PathBuf>, String> {
    select_file("Programs (*.exe)\0*.exe\0All files (*.*)\0*.*\0\0")
}
fn select_argument_file() -> Result<Option<PathBuf>, String> {
    select_file("All files (*.*)\0*.*\0\0")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TerminalProfile {
    name: String,
    executable: String,
    arguments_template: String,
}
fn default_terminals() -> Vec<TerminalProfile> {
    vec![
        TerminalProfile {
            name: "Command Prompt".into(),
            executable: "cmd.exe".into(),
            arguments_template: "/k {command}".into(),
        },
        TerminalProfile {
            name: "WezTerm (Command Prompt)".into(),
            executable: "wezterm-gui.exe".into(),
            arguments_template: "start -- cmd.exe /k {command}".into(),
        },
        TerminalProfile {
            name: "Git Bash".into(),
            executable: r"C:\Program Files\Git\git-bash.exe".into(),
            arguments_template: "--login -i -c \"{command}; exec bash -i\"".into(),
        },
    ]
}
fn default_alias_file() -> String {
    "%USERPROFILE%\\aliases.macros".into()
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
enum TimeUnit {
    Seconds,
    #[default]
    Minutes,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct ExtraFeatures {
    start_in_tray: bool,
    tray_power_mouse: bool,
    tray_shutdown_menu: bool,
    tray_main_background: bool,
    tray_shutdown_background: bool,
    tray_image: bool,
    tray_terminals: bool,
    tray_backup: bool,
    feature_name: String,
    cursor_mover_enabled: bool,
    #[serde(alias = "cursor_period_minutes")]
    cursor_period: u32,
    cursor_period_unit: TimeUnit,
    cursor_distance: u32,
}
impl Default for ExtraFeatures {
    fn default() -> Self {
        Self {
            start_in_tray: false,
            tray_power_mouse: false,
            tray_shutdown_menu: false,
            tray_main_background: false,
            tray_shutdown_background: false,
            tray_image: false,
            tray_terminals: false,
            tray_backup: false,
            feature_name: "Power mouse".into(),
            cursor_mover_enabled: false,
            cursor_period: 5,
            cursor_period_unit: TimeUnit::Minutes,
            cursor_distance: 2,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct AppConfig {
    macros: Vec<Macro>,
    #[serde(default = "default_terminals")]
    terminals: Vec<TerminalProfile>,
    #[serde(default = "default_alias_file")]
    alias_file: String,
    #[serde(default)]
    extra_features: ExtraFeatures,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredConfig {
    Current(AppConfig),
    Legacy(Vec<Macro>),
}
fn decode_config(data: &[u8]) -> Result<AppConfig, String> {
    match serde_json::from_slice::<StoredConfig>(data).map_err(|e| e.to_string())? {
        StoredConfig::Current(config) => Ok(config),
        StoredConfig::Legacy(macros) => Ok(AppConfig {
            macros,
            terminals: default_terminals(),
            alias_file: default_alias_file(),
            extra_features: ExtraFeatures::default(),
        }),
    }
}
fn read_aliases(path: &str) -> Result<Vec<(String, String)>, String> {
    let environment = current_user_environment()?;
    let path = expand_variables(path.trim().trim_matches('"'), &environment);
    let content =
        fs::read_to_string(&path).map_err(|e| format!("Cannot read alias file {path}: {e}"))?;
    let mut aliases: Vec<(String, String)> = Vec::new();
    for line in content.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty()
            || line.starts_with(';')
            || line.starts_with('#')
            || line.starts_with("::")
        {
            continue;
        }
        if let Some((name, body)) = line.split_once('=') {
            if !name.trim().is_empty() && !body.trim().is_empty() {
                aliases.push((name.trim().into(), body.trim().into()));
            }
        }
    }
    aliases.sort_by_key(|(name, _)| name.to_lowercase());
    Ok(aliases)
}
fn doskey_to_cmd(body: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c != '$' {
            result.push(c);
            continue;
        }
        match chars.next() {
            Some('t' | 'T') => result.push_str(" & "),
            Some('g' | 'G') => result.push('>'),
            Some('l' | 'L') => result.push('<'),
            Some('b' | 'B') => result.push('|'),
            Some('$') => result.push('$'),
            Some(other) => return Err(format!("DOSKEY parameter ${other} needs manual editing")),
            None => return Err("Trailing $ needs manual editing".into()),
        }
    }
    Ok(result)
}
fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Keyforge")
        .join("macros.json")
}
// Create the starter file only when it does not already exist. An unreadable or
// invalid existing file is kept intact for the user to recover.
fn load() -> Result<AppConfig, String> {
    let path = config_path();
    match fs::read(&path) {
        Ok(data) => {
            decode_config(&data).map_err(|error| format!("Cannot read {}: {error}", path.display()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let config = AppConfig {
                macros: defaults(),
                terminals: default_terminals(),
                alias_file: default_alias_file(),
                extra_features: ExtraFeatures::default(),
            };
            save(&config)?;
            Ok(config)
        }
        Err(error) => Err(format!("Cannot read {}: {error}", path.display())),
    }
}

fn save(config: &AppConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    }
    let data = serde_json::to_vec_pretty(config).map_err(|error| error.to_string())?;
    fs::write(&path, data).map_err(|error| format!("Cannot save {}: {error}", path.display()))
}
fn parse_hotkey(m: &Macro) -> Option<HotKey> {
    let code = match m.key.to_uppercase().as_str() {
        "A" => Code::KeyA,
        "B" => Code::KeyB,
        "C" => Code::KeyC,
        "D" => Code::KeyD,
        "E" => Code::KeyE,
        "F" => Code::KeyF,
        "G" => Code::KeyG,
        "H" => Code::KeyH,
        "I" => Code::KeyI,
        "J" => Code::KeyJ,
        "K" => Code::KeyK,
        "L" => Code::KeyL,
        "M" => Code::KeyM,
        "N" => Code::KeyN,
        "O" => Code::KeyO,
        "P" => Code::KeyP,
        "Q" => Code::KeyQ,
        "R" => Code::KeyR,
        "S" => Code::KeyS,
        "T" => Code::KeyT,
        "U" => Code::KeyU,
        "V" => Code::KeyV,
        "W" => Code::KeyW,
        "X" => Code::KeyX,
        "Y" => Code::KeyY,
        "Z" => Code::KeyZ,
        "ESC" => Code::Escape,
        "SPACE" => Code::Space,
        "TAB" => Code::Tab,
        "DELETE" | "DEL" => Code::Delete,
        s if s.starts_with('F') => match s[1..].parse::<u8>().ok()? {
            1 => Code::F1,
            2 => Code::F2,
            3 => Code::F3,
            4 => Code::F4,
            5 => Code::F5,
            6 => Code::F6,
            7 => Code::F7,
            8 => Code::F8,
            9 => Code::F9,
            10 => Code::F10,
            11 => Code::F11,
            12 => Code::F12,
            _ => return None,
        },
        _ => return None,
    };
    let mut mods = Modifiers::empty();
    for s in &m.modifiers {
        mods |= match s.to_lowercase().as_str() {
            "ctrl" | "lctrl" | "rctrl" => Modifiers::CONTROL,
            "alt" => Modifiers::ALT,
            "altgr" => Modifiers::CONTROL | Modifiers::ALT,
            "shift" => Modifiers::SHIFT,
            "win" | "meta" => Modifiers::META,
            _ => return None,
        };
    }
    Some(HotKey::new(Some(mods), code))
}
// Build a fresh environment for the signed-in user so edits made since
// Keyforge started are reflected in subsequent launches.
#[cfg(windows)]
fn current_user_environment() -> Result<HashMap<String, String>, String> {
    use windows::Win32::{
        Foundation::{CloseHandle, HANDLE},
        Security::TOKEN_QUERY,
        System::{
            Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock},
            Threading::{GetCurrentProcess, OpenProcessToken},
        },
    };
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|e| format!("Cannot read user environment: {e}"))?;
        let mut block = std::ptr::null_mut();
        let created = CreateEnvironmentBlock(&mut block, token, false);
        let _ = CloseHandle(token);
        created.map_err(|e| format!("Cannot read user environment: {e}"))?;
        let mut vars = HashMap::new();
        let mut current = block.cast::<u16>();
        while *current != 0 {
            let start = current;
            while *current != 0 {
                current = current.add(1);
            }
            let data = std::slice::from_raw_parts(start, current.offset_from(start) as usize);
            let entry = String::from_utf16_lossy(data);
            if let Some((key, value)) = entry.split_once('=') {
                if !key.is_empty() {
                    vars.insert(key.to_ascii_uppercase(), value.to_owned());
                }
            }
            current = current.add(1);
        }
        let _ = DestroyEnvironmentBlock(block);
        Ok(vars)
    }
}
#[cfg(not(windows))]
fn current_user_environment() -> Result<HashMap<String, String>, String> {
    Ok(std::env::vars()
        .map(|(k, v)| (k.to_ascii_uppercase(), v))
        .collect())
}

fn expand_variables(value: &str, env: &HashMap<String, String>) -> String {
    let mut result = String::new();
    let mut remaining = value;
    while let Some(open) = remaining.find('%') {
        result.push_str(&remaining[..open]);
        let rest = &remaining[open + 1..];
        if let Some(close) = rest.find('%') {
            let name = &rest[..close];
            if let Some(replacement) = env.get(&name.to_ascii_uppercase()) {
                result.push_str(replacement);
            } else {
                result.push('%');
                result.push_str(name);
                result.push('%');
            }
            remaining = &rest[close + 1..];
        } else {
            result.push('%');
            remaining = rest;
            break;
        }
    }
    result.push_str(remaining);
    result
}

fn executable_on_path(name: &str, env: &HashMap<String, String>) -> Option<PathBuf> {
    if name.contains(['\\', '/', ':']) {
        return None;
    }
    let filename = if std::path::Path::new(name).extension().is_none() {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    env.get("PATH").and_then(|path| {
        std::env::split_paths(path)
            .map(|folder| folder.join(&filename))
            .find(|candidate| candidate.is_file())
    })
}

// Windows' App Paths entries are used by shell launchers but not CreateProcess.
#[cfg(windows)]
fn app_paths_executable(name: &str) -> Option<PathBuf> {
    use windows::{
        core::PCWSTR,
        Win32::System::Registry::{
            RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_EXPAND_SZ,
            RRF_RT_REG_SZ,
        },
    };
    if name.contains(['\\', '/', ':']) {
        return None;
    }
    let name = if name.to_ascii_lowercase().ends_with(".exe") {
        name.to_owned()
    } else {
        format!("{name}.exe")
    };
    let key = format!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{name}");
    let wide: Vec<u16> = key.encode_utf16().chain(Some(0)).collect();
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        unsafe {
            let mut size = 0u32;
            if RegGetValueW(
                root,
                PCWSTR(wide.as_ptr()),
                PCWSTR::null(),
                RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                None,
                None,
                Some(&mut size),
            )
            .0 != 0
                || size == 0
            {
                continue;
            }
            let mut data = vec![0u16; (size as usize + 1) / 2];
            if RegGetValueW(
                root,
                PCWSTR(wide.as_ptr()),
                PCWSTR::null(),
                RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                None,
                Some(data.as_mut_ptr().cast()),
                Some(&mut size),
            )
            .0 == 0
            {
                let end = data.iter().position(|&c| c == 0).unwrap_or(data.len());
                let value = String::from_utf16_lossy(&data[..end]);
                let path = PathBuf::from(value.trim().trim_matches('"'));
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }
    None
}
#[cfg(not(windows))]
fn app_paths_executable(_: &str) -> Option<PathBuf> {
    None
}

// EnumWindows visits top-level windows in z-order, so the first match is
// the most recently foregrounded suitable window for this executable.
#[cfg(windows)]
fn focus_existing_window(
    executable: &std::path::Path,
    match_full_path: bool,
) -> Result<bool, String> {
    use windows::{
        core::PWSTR,
        Win32::{
            Foundation::{CloseHandle, BOOL, HWND, LPARAM},
            System::Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
            UI::WindowsAndMessaging::{
                EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
                IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE,
            },
        },
    };
    struct Search {
        wanted: String,
        full_path: bool,
        found: HWND,
    }
    unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> BOOL {
        let search = &mut *(data.0 as *mut Search);
        if !IsWindowVisible(window).as_bool() || GetWindowTextLengthW(window) == 0 {
            return BOOL(1);
        }
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return BOOL(1);
        };
        let mut buffer = vec![0u16; 32768];
        let mut len = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        if result.is_err() {
            return BOOL(1);
        }
        let path = String::from_utf16_lossy(&buffer[..len as usize]);
        let candidate = if search.full_path {
            path.as_str()
        } else {
            std::path::Path::new(&path)
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or("")
        };
        if candidate.eq_ignore_ascii_case(&search.wanted) {
            search.found = window;
            return BOOL(0);
        }
        BOOL(1)
    }
    let wanted = if match_full_path {
        std::fs::canonicalize(executable).unwrap_or_else(|_| executable.to_path_buf())
    } else {
        executable.to_path_buf()
    };
    let mut search = Search {
        wanted: wanted
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_owned(),
        full_path: match_full_path,
        found: HWND::default(),
    };
    if !match_full_path && !search.wanted.to_ascii_lowercase().ends_with(".exe") {
        search.wanted.push_str(".exe");
    }
    unsafe {
        // EnumWindows returns an error when the callback stops after a match.
        let _ = EnumWindows(Some(visit), LPARAM((&mut search as *mut Search) as isize));
        if search.found.0.is_null() {
            return Ok(false);
        }
        if IsIconic(search.found).as_bool() {
            let _ = ShowWindow(search.found, SW_RESTORE);
        }
        if SetForegroundWindow(search.found).as_bool() {
            Ok(true)
        } else {
            Err("A matching window was found, but Windows would not allow it to be focused".into())
        }
    }
}
#[cfg(not(windows))]
fn focus_existing_window(_: &std::path::Path, _: bool) -> Result<bool, String> {
    Ok(false)
}

fn alert_header(item: &Macro) -> String {
    let feature = HOTKEY_ENGINE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|engine| engine.extra_features.feature_name.clone())
            .unwrap_or_else(|| "Power mouse".into())
    });
    format!(
        "{}\n{}",
        item.name,
        action_label(&item.action, item.volume_percent, &feature)
    )
}

// Both the shortcut and Test action use the same alert behavior.
fn trigger(item: &Macro) -> Result<(), String> {
    perform_action(item)?;
    if item.alert_enabled {
        let header = alert_header(item);
        let message = if item.alert_message.trim().is_empty() {
            header
        } else {
            format!("{header}\n\n{}", item.alert_message)
        };
        let state = if matches!(
            item.action,
            Action::ToggleCursorMover | Action::EnableCursorMover | Action::DisableCursorMover
        ) {
            HOTKEY_ENGINE.with(|slot| {
                slot.borrow()
                    .as_ref()
                    .map(|engine| engine.extra_features.cursor_mover_enabled)
            })
        } else {
            None
        };
        show_macro_alert(format_alert_message(&message, state), 3000, false);
    }
    Ok(())
}

fn format_alert_message(message: &str, state: Option<bool>) -> String {
    match state {
        Some(true) => message.replace("${state}", "enabled"),
        Some(false) => message.replace("${state}", "disabled"),
        None => message.to_owned(),
    }
}

fn public_hotkey_error(item: &Macro, error: &str) -> String {
    if item.action == Action::Launch {
        if let Some((_, detail)) = error
            .strip_prefix("Could not start ")
            .and_then(|text| text.split_once(": "))
        {
            return format!("Could not start program: {detail}");
        }
    }
    if item.action == Action::EjectDrive {
        if let Some((_, detail)) = error.split_once("(MCI error ") {
            return format!("Could not eject optical drive (MCI error {detail}");
        }
    }
    let target = item.target.trim().trim_matches('"');
    if target.len() < 2 {
        return error.to_owned();
    }
    let mut message = error.replace(target, "[target]");
    if let Ok(environment) = current_user_environment() {
        let expanded = expand_variables(target, &environment);
        if expanded.len() >= 2 {
            message = message.replace(&expanded, "[target]");
        }
    }
    message
}

fn error_alert_message(item: &Macro, error: &str) -> String {
    let default = public_hotkey_error(item, error);
    let details = if item.error_alert_message.trim().is_empty() {
        default.clone()
    } else {
        item.error_alert_message.replace("${error}", &default)
    };
    format!("{}\n\n{}", alert_header(item), details)
}

#[cfg(windows)]
thread_local! {
    static ALERT_DEADLINE: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

#[cfg(windows)]
fn show_macro_alert(message: String, timeout_ms: u32, is_error: bool) {
    std::thread::spawn(move || {
        use windows::{
            core::PCWSTR,
            Win32::{
                Foundation::{BOOL, HWND, LPARAM, WPARAM},
                System::Threading::GetCurrentThreadId,
                UI::WindowsAndMessaging::{
                    EnumThreadWindows, GetClassNameW, KillTimer, MessageBoxW, PostMessageW,
                    SetTimer, SetWindowTextW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK, WM_CLOSE,
                },
            },
        };
        unsafe extern "system" fn update_dialog(window: HWND, seconds: LPARAM) -> BOOL {
            let mut class = [0u16; 32];
            let length = GetClassNameW(window, &mut class);
            if String::from_utf16_lossy(&class[..length.max(0) as usize]) == "#32770" {
                if seconds.0 == 0 {
                    let _ = PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0));
                } else {
                    let title: Vec<u16> = format!("Keyforge - closes in {}s", seconds.0)
                        .encode_utf16()
                        .chain(Some(0))
                        .collect();
                    let _ = SetWindowTextW(window, PCWSTR(title.as_ptr()));
                }
            }
            BOOL(1)
        }
        unsafe extern "system" fn timeout(_: HWND, _: u32, _: usize, _: u32) {
            let seconds = ALERT_DEADLINE.with(|deadline| {
                deadline
                    .get()
                    .map(|deadline| {
                        let millis = deadline
                            .saturating_duration_since(std::time::Instant::now())
                            .as_millis();
                        ((millis + 999) / 1000) as isize
                    })
                    .unwrap_or(0)
            });
            let _ = EnumThreadWindows(GetCurrentThreadId(), Some(update_dialog), LPARAM(seconds));
        }
        let text: Vec<u16> = message
            .replace('\0', "")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let title: Vec<u16> = format!("Keyforge - closes in {}s", (timeout_ms + 999) / 1000)
            .encode_utf16()
            .chain(Some(0))
            .collect();
        unsafe {
            ALERT_DEADLINE.with(|deadline| {
                deadline.set(Some(
                    std::time::Instant::now()
                        + std::time::Duration::from_millis(u64::from(timeout_ms)),
                ))
            });
            let timer = SetTimer(HWND::default(), 0, 100, Some(timeout));
            if timer == 0 {
                return;
            }
            let _ = MessageBoxW(
                HWND::default(),
                PCWSTR(text.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_OK
                    | if is_error {
                        MB_ICONERROR
                    } else {
                        MB_ICONINFORMATION
                    },
            );
            let _ = KillTimer(HWND::default(), timer);
            ALERT_DEADLINE.with(|deadline| deadline.set(None));
        }
    });
}
#[cfg(not(windows))]
fn show_macro_alert(_: String, _: u32, _: bool) {}

#[cfg(windows)]
fn launch_elevated(
    program: &std::path::Path,
    arguments: &str,
    directory: Option<&str>,
) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        core::PCWSTR,
        Win32::UI::{
            Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    };
    let file: Vec<u16> = program.as_os_str().encode_wide().chain(Some(0)).collect();
    let args: Vec<u16> = arguments.encode_utf16().chain(Some(0)).collect();
    let folder: Vec<u16> = directory
        .unwrap_or("")
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let verb: Vec<u16> = "runas".encode_utf16().chain(Some(0)).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: if arguments.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(args.as_ptr())
        },
        lpDirectory: if directory.is_none() {
            PCWSTR::null()
        } else {
            PCWSTR(folder.as_ptr())
        },
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info).map_err(|error| error.to_string()) }
}
#[cfg(not(windows))]
fn launch_elevated(_: &std::path::Path, _: &str, _: Option<&str>) -> Result<(), String> {
    Err("Administrator launch requires Windows".into())
}

// A test runs the action itself; it does not simulate the shortcut.
fn perform_action(item: &Macro) -> Result<(), String> {
    match item.action {
        Action::Launch => {
            let environment = current_user_environment()?;
            let expanded_target = expand_variables(item.target.trim(), &environment);
            let executable = expanded_target.trim_matches('"');
            if executable.is_empty() {
                return Err("Enter a program path first".into());
            }
            let make_command = |program: &std::path::Path| {
                let mut command = Command::new(program);
                command.env_clear().envs(&environment);
                let expanded_directory =
                    expand_variables(item.working_directory.trim(), &environment);
                let directory = expanded_directory.trim_matches('"');
                if !directory.is_empty() {
                    command.current_dir(directory);
                } else {
                    let filename = std::path::Path::new(executable)
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or(executable);
                    if [
                        "cmd",
                        "cmd.exe",
                        "powershell",
                        "powershell.exe",
                        "pwsh",
                        "pwsh.exe",
                    ]
                    .iter()
                    .any(|name| filename.eq_ignore_ascii_case(name))
                    {
                        if let Some(profile) = environment.get("USERPROFILE") {
                            command.current_dir(profile);
                        }
                    }
                }
                if !item.arguments.trim().is_empty() {
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        command.raw_arg(expand_variables(item.arguments.trim(), &environment));
                    }
                    #[cfg(not(windows))]
                    {
                        return Err("Launch arguments require Windows".into());
                    }
                }
                Ok::<Command, String>(command)
            };
            let found_path = executable_on_path(executable, &environment)
                .or_else(|| app_paths_executable(executable));
            let is_explicit_path = executable.contains(['\\', '/', ':']);
            let resolved = found_path.unwrap_or_else(|| PathBuf::from(executable));
            if item.focus_existing
                && !item.run_as_admin
                && focus_existing_window(&resolved, is_explicit_path || resolved.is_absolute())?
            {
                return Ok(());
            }
            if item.run_as_admin {
                let arguments = expand_variables(item.arguments.trim(), &environment);
                let expanded_directory =
                    expand_variables(item.working_directory.trim(), &environment);
                let explicit_directory = expanded_directory.trim_matches('"');
                let filename = resolved
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or(executable);
                let is_terminal = [
                    "cmd",
                    "cmd.exe",
                    "powershell",
                    "powershell.exe",
                    "pwsh",
                    "pwsh.exe",
                ]
                .iter()
                .any(|name| filename.eq_ignore_ascii_case(name));
                let directory = if !explicit_directory.is_empty() {
                    Some(explicit_directory)
                } else if is_terminal {
                    environment.get("USERPROFILE").map(String::as_str)
                } else {
                    None
                };
                return launch_elevated(&resolved, &arguments, directory)
                    .map_err(|error| format!("Could not start {executable}: {error}"));
            }
            let result = make_command(&resolved)?.spawn();
            let result = match result {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    if let Some(path) = app_paths_executable(executable) {
                        make_command(&path)?.spawn()
                    } else {
                        Err(error)
                    }
                }
                result => result,
            };
            result
                .map(|_| ())
                .map_err(|error| format!("Could not start {executable}: {error}"))
        }
        Action::VolumeUp => media(0xAF),
        Action::VolumeDown => media(0xAE),
        Action::Mute => media(0xAD),
        Action::VolumeIncreaseFivePercent => {
            change_volume(f32::from(item.volume_percent.clamp(1, 100)) / 100.0)
        }
        Action::VolumeDecreaseFivePercent => {
            change_volume(-f32::from(item.volume_percent.clamp(1, 100)) / 100.0)
        }
        Action::EmptyRecycleBin => empty_recycle_bin(),
        Action::EjectDrive => eject_drive(&item.target),
        Action::SafelyRemoveDevice => safely_remove_device(&item.target),
        Action::ToggleCursorMover => set_cursor_mover(None),
        Action::EnableCursorMover => set_cursor_mover(Some(true)),
        Action::DisableCursorMover => set_cursor_mover(Some(false)),
        Action::ShutdownMenu => open_shutdown_menu(),
        Action::EnvironmentVariables => Command::new("rundll32.exe")
            .arg("sysdm.cpl,EditEnvironmentVariables")
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Cannot open environment variables: {e}")),
    }
}
#[cfg(windows)]
fn change_volume(delta: f32) -> Result<(), String> {
    use windows::Win32::{
        Media::Audio::{
            eConsole, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
            MMDeviceEnumerator,
        },
        System::Com::{CoCreateInstance, CLSCTX_ALL},
    };
    unsafe {
        use windows::Win32::System::Com::{
            CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
        };
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // RPC_E_CHANGED_MODE means this thread is already initialized differently.
        if initialized.is_err() && initialized.0 as u32 != 0x80010106 {
            return Err(format!("Cannot initialize audio: {initialized:?}"));
        }
        let result = (|| -> Result<(), String> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| e.to_string())?;
            let device = enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .map_err(|e| e.to_string())?;
            let volume: IAudioEndpointVolume = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| e.to_string())?;
            let current = volume
                .GetMasterVolumeLevelScalar()
                .map_err(|e| e.to_string())?;
            volume
                .SetMasterVolumeLevelScalar((current + delta).clamp(0.0, 1.0), std::ptr::null())
                .map_err(|e| e.to_string())
        })();
        if initialized.is_ok() {
            CoUninitialize();
        }
        result
    }
}
#[cfg(not(windows))]
fn change_volume(_: f32) -> Result<(), String> {
    Err("Volume control requires Windows".into())
}

#[cfg(windows)]
fn empty_recycle_bin() -> Result<(), String> {
    use windows::{
        core::PCWSTR,
        Win32::{Foundation::HWND, UI::Shell::SHEmptyRecycleBinW},
    };
    // Flags 0 preserves Windows' confirmation and progress dialogs.
    unsafe {
        SHEmptyRecycleBinW(HWND::default(), PCWSTR::null(), 0)
            .map_err(|e| format!("Recycle Bin was not emptied: {e}"))
    }
}
#[cfg(not(windows))]
fn empty_recycle_bin() -> Result<(), String> {
    Err("Recycle Bin requires Windows".into())
}

#[derive(Clone)]
struct RemovableDevice {
    id: String,
    name: String,
}

#[cfg(windows)]
fn removable_devices() -> Result<Vec<RemovableDevice>, String> {
    use windows::{core::PCWSTR, Win32::Devices::DeviceAndDriverInstallation::*};
    unsafe {
        let mut size = 0;
        let flags = CM_GETIDLIST_FILTER_PRESENT;
        let result = CM_Get_Device_ID_List_SizeW(&mut size, PCWSTR::null(), flags);
        if result != CR_SUCCESS {
            return Err(format!("Cannot list devices (error {})", result.0));
        }
        let mut buffer = vec![0u16; size as usize];
        let result = CM_Get_Device_ID_ListW(PCWSTR::null(), &mut buffer, flags);
        if result != CR_SUCCESS {
            return Err(format!(
                "Cannot list devices (error {}); try refreshing",
                result.0
            ));
        }
        let mut devices = Vec::new();
        for id in buffer.split(|c| *c == 0).filter(|id| !id.is_empty()) {
            let mut id_wide = id.to_vec();
            id_wide.push(0);
            let mut node = 0;
            if CM_Locate_DevNodeW(
                &mut node,
                PCWSTR(id_wide.as_ptr()),
                CM_LOCATE_DEVNODE_NORMAL,
            ) != CR_SUCCESS
            {
                continue;
            }
            let mut capabilities = 0u32;
            let mut length = 4u32;
            if CM_Get_DevNode_Registry_PropertyW(
                node,
                CM_DRP_CAPABILITIES,
                None,
                Some((&mut capabilities as *mut u32).cast()),
                &mut length,
                0,
            ) != CR_SUCCESS
                || capabilities & (CM_DEVCAP_REMOVABLE.0 | CM_DEVCAP_EJECTSUPPORTED.0) == 0
            {
                continue;
            }
            let mut name = vec![0u16; 1024];
            let mut bytes = (name.len() * 2) as u32;
            let mut result = CM_Get_DevNode_Registry_PropertyW(
                node,
                CM_DRP_FRIENDLYNAME,
                None,
                Some(name.as_mut_ptr().cast()),
                &mut bytes,
                0,
            );
            if result != CR_SUCCESS {
                bytes = (name.len() * 2) as u32;
                result = CM_Get_DevNode_Registry_PropertyW(
                    node,
                    CM_DRP_DEVICEDESC,
                    None,
                    Some(name.as_mut_ptr().cast()),
                    &mut bytes,
                    0,
                );
            }
            let id = String::from_utf16_lossy(id);
            let label = if result == CR_SUCCESS {
                String::from_utf16_lossy(
                    &name[..name.iter().position(|c| *c == 0).unwrap_or(name.len())],
                )
            } else {
                id.clone()
            };
            devices.push(RemovableDevice { id, name: label });
        }
        devices.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        Ok(devices)
    }
}
#[cfg(not(windows))]
fn removable_devices() -> Result<Vec<RemovableDevice>, String> {
    Err("Device removal requires Windows".into())
}

#[cfg(windows)]
fn safely_remove_device(id: &str) -> Result<(), String> {
    use windows::{core::PCWSTR, Win32::Devices::DeviceAndDriverInstallation::*};
    if !removable_devices()?
        .iter()
        .any(|device| device.id.eq_ignore_ascii_case(id))
    {
        return Err("Device is not connected or no longer reports that it can be removed".into());
    }
    let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let mut node = 0;
        let result = CM_Locate_DevNodeW(&mut node, PCWSTR(wide.as_ptr()), CM_LOCATE_DEVNODE_NORMAL);
        if result != CR_SUCCESS {
            return Err(format!("Device is unavailable (error {})", result.0));
        }
        let mut veto = PNP_VETO_TYPE(0);
        let mut veto_name = vec![0u16; 1024];
        let result = CM_Request_Device_EjectW(node, Some(&mut veto), Some(&mut veto_name), 0);
        if result == CR_SUCCESS {
            Ok(())
        } else {
            let name = String::from_utf16_lossy(
                &veto_name[..veto_name
                    .iter()
                    .position(|c| *c == 0)
                    .unwrap_or(veto_name.len())],
            );
            Err(format!("Windows could not safely remove the device (error {}, veto {} {}). Close apps using it and try again.", result.0, veto.0, name))
        }
    }
}
#[cfg(not(windows))]
fn safely_remove_device(_: &str) -> Result<(), String> {
    Err("Device removal requires Windows".into())
}

#[cfg(windows)]
fn optical_drives() -> Vec<String> {
    use windows::{
        core::PCWSTR,
        Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives},
    };
    let mask = unsafe { GetLogicalDrives() };
    (0..26)
        .filter_map(|index| {
            if mask & (1 << index) == 0 {
                return None;
            }
            let drive = format!("{}:", (b'A' + index as u8) as char);
            let root: Vec<u16> = format!("{drive}\\").encode_utf16().chain(Some(0)).collect();
            if unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) } == 5 {
                Some(drive)
            } else {
                None
            }
        })
        .collect()
}
#[cfg(not(windows))]
fn optical_drives() -> Vec<String> {
    Vec::new()
}

#[cfg(windows)]
fn eject_drive(target: &str) -> Result<(), String> {
    use windows::{
        core::PCWSTR,
        Win32::{Foundation::HWND, Media::Multimedia::mciSendStringW},
    };
    let target = target.trim().trim_end_matches([':', '\\', '/']);
    if target.len() != 1 || !target.as_bytes()[0].is_ascii_alphabetic() {
        return Err("Enter a drive letter such as E:".into());
    }
    let send = |command: &str| {
        let wide: Vec<u16> = command.encode_utf16().chain(Some(0)).collect();
        unsafe { mciSendStringW(PCWSTR(wide.as_ptr()), None, HWND::default()) }
    };
    let alias = "keyforge_cd_drive";
    let code = send(&format!(
        "open {}: type cdaudio alias {alias}",
        target.to_ascii_uppercase()
    ));
    if code != 0 {
        return Err(format!(
            "Cannot open optical drive {target}: (MCI error {code})"
        ));
    }
    let result = send(&format!("set {alias} door open"));
    let _ = send(&format!("close {alias}"));
    if result == 0 {
        Ok(())
    } else {
        Err(format!(
            "Cannot eject optical drive {target}: (MCI error {result})"
        ))
    }
}
#[cfg(not(windows))]
fn eject_drive(_: &str) -> Result<(), String> {
    Err("Drive eject requires Windows".into())
}

#[cfg(windows)]
fn media(vk: u16) -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    };
    unsafe {
        let down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        if SendInput(&[down, up], std::mem::size_of::<INPUT>() as i32) != 2 {
            return Err("Windows could not send the volume keys".into());
        }
    }
    Ok(())
}
#[cfg(not(windows))]
fn media(_: u16) -> Result<(), String> {
    Err("Volume controls require Windows".into())
}
// The manager and the Windows timer both live on the GUI message thread.
// Timer messages continue to be dispatched even when the viewport is hidden.
struct HotkeyEngine {
    context: egui::Context,
    manager: GlobalHotKeyManager,
    registered: Vec<HotKey>,
    macros: Vec<Macro>,
    statuses: Vec<String>,
    actions: std::sync::Arc<std::sync::RwLock<HashMap<u32, Macro>>>,
    scroll_on: bool,
    suspended: bool,
    timer_id: usize,
    tray: Option<TrayIcon>,
    extra_features: ExtraFeatures,
    last_cursor_move: std::time::Instant,
    cursor_return: Option<(std::time::Instant, i32)>,
    errors: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}
impl HotkeyEngine {
    fn update_tray_indicator(&self) {
        if let Some(tray) = &self.tray {
            let result = tray_icon_with_status(self.extra_features.cursor_mover_enabled)
                .and_then(|icon| tray.set_icon(Some(icon)).map_err(|error| error.to_string()));
            if let Err(error) = result {
                if let Ok(mut message) = self.errors.lock() {
                    *message = Some(format!("Cannot update tray icon: {error}"));
                }
            }
        }
    }
    fn clear(&mut self) {
        for hotkey in self.registered.drain(..) {
            let _ = self.manager.unregister(hotkey);
        }
        if let Ok(mut actions) = self.actions.write() {
            actions.clear();
        }
    }
    fn refresh(&mut self) {
        self.clear();
        self.statuses = vec!["Disabled".into(); self.macros.len()];
        if self.suspended {
            return;
        }
        for (index, item) in self
            .macros
            .iter()
            .enumerate()
            .filter(|(_, item)| item.enabled)
        {
            if item.scroll_lock && !self.scroll_on {
                self.statuses[index] = "Waiting for Scroll Lock".into();
                continue;
            }
            match parse_hotkey(item) {
                Some(hotkey) => match self.manager.register(hotkey) {
                    Ok(()) => {
                        if let Ok(mut actions) = self.actions.write() {
                            actions.insert(hotkey.id(), item.clone());
                        }
                        self.registered.push(hotkey);
                        self.statuses[index] = "Registered".into();
                    }
                    Err(error) => self.statuses[index] = format!("Unavailable: {error}"),
                },
                None => self.statuses[index] = "Invalid shortcut".into(),
            }
        }
    }
}
#[cfg(windows)]
fn move_cursor(dx: i32) -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEEVENTF_MOVE_NOCOALESCE,
        MOUSEINPUT,
    };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy: 0,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_MOVE_NOCOALESCE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    if unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) } == 1 {
        Ok(())
    } else {
        Err("Windows could not move the cursor".into())
    }
}

thread_local! { static HOTKEY_ENGINE: std::cell::RefCell<Option<HotkeyEngine>> = const { std::cell::RefCell::new(None) }; }
#[cfg(windows)]
unsafe extern "system" fn scroll_timer(
    _: windows::Win32::Foundation::HWND,
    _: u32,
    _: usize,
    _: u32,
) {
    let _ = std::panic::catch_unwind(|| {
        HOTKEY_ENGINE.with(|slot| {
            if let Ok(mut slot) = slot.try_borrow_mut() {
                if let Some(engine) = slot.as_mut() {
                    if let Some((started, distance)) = engine.cursor_return {
                        if started.elapsed() >= std::time::Duration::from_millis(250) {
                            engine.cursor_return = None;
                            if let Err(error) = move_cursor(-distance) {
                                if let Ok(mut message) = engine.errors.lock() {
                                    *message = Some(error);
                                }
                                engine.context.request_repaint();
                            }
                        }
                    }
                    if engine.extra_features.cursor_mover_enabled
                        && engine.cursor_return.is_none()
                        && engine.last_cursor_move.elapsed()
                            >= std::time::Duration::from_secs(
                                u64::from(engine.extra_features.cursor_period.clamp(1, 1440))
                                    * if engine.extra_features.cursor_period_unit
                                        == TimeUnit::Minutes
                                    {
                                        60
                                    } else {
                                        1
                                    },
                            )
                    {
                        engine.last_cursor_move = std::time::Instant::now();
                        let distance = engine.extra_features.cursor_distance.clamp(1, 100) as i32;
                        match move_cursor(distance) {
                            Ok(()) => {
                                engine.cursor_return = Some((std::time::Instant::now(), distance))
                            }
                            Err(error) => {
                                if let Ok(mut message) = engine.errors.lock() {
                                    *message = Some(error);
                                }
                                engine.context.request_repaint();
                            }
                        }
                    }
                    if engine
                        .macros
                        .iter()
                        .any(|item| item.enabled && item.scroll_lock)
                    {
                        let scroll_on = scroll_lock_on();
                        if scroll_on != engine.scroll_on {
                            engine.scroll_on = scroll_on;
                            if !engine.suspended {
                                engine.refresh();
                            }
                            engine.context.request_repaint();
                        }
                    }
                }
            }
        });
    });
}

fn set_cursor_mover(desired: Option<bool>) -> Result<(), String> {
    let mut config = load()?;
    let enabled = desired.unwrap_or(!config.extra_features.cursor_mover_enabled);
    if enabled == config.extra_features.cursor_mover_enabled {
        return Ok(());
    }
    config.extra_features.cursor_mover_enabled = enabled;
    if config.extra_features.cursor_mover_enabled
        && HOTKEY_ENGINE.with(|slot| {
            slot.borrow()
                .as_ref()
                .is_none_or(|engine| engine.timer_id == 0)
        })
    {
        return Err(
            "Cursor movement is unavailable because the Windows timer could not start".into(),
        );
    }
    save(&config)?;
    HOTKEY_ENGINE.with(|slot| {
        if let Some(engine) = slot.borrow_mut().as_mut() {
            engine.extra_features = config.extra_features;
            engine.last_cursor_move = std::time::Instant::now();
            engine.update_tray_indicator();
        }
    });
    Ok(())
}

struct App {
    pending_tray_action: Option<String>,
    tray_events: std::sync::mpsc::Receiver<tray_icon::menu::MenuId>,
    tray_event_sender: std::sync::mpsc::Sender<tray_icon::menu::MenuId>,
    startup_hide_pending: bool,
    startup_hide_at: Option<std::time::Instant>,
    main_background: Option<egui::TextureHandle>,
    #[cfg(windows)]
    window_handle: windows::Win32::Foundation::HWND,
    #[cfg(windows)]
    taskbar_icon: Option<windows::Win32::UI::WindowsAndMessaging::HICON>,
    macros: Vec<Macro>,
    terminals: Vec<TerminalProfile>,
    alias_file: String,
    show_terminals: bool,
    terminal_draft: Vec<TerminalProfile>,
    alias_file_draft: String,
    terminal_error: String,
    selected_terminal: usize,
    terminal_command: String,
    aliases: Vec<(String, String)>,
    alias_filter: String,
    alias_message: String,
    show_aliases: bool,
    active_actions: std::sync::Arc<std::sync::RwLock<HashMap<u32, Macro>>>,
    hotkey_error: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    _tray: Option<TrayIcon>,
    open_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
    edit: Option<usize>,
    editing: bool,
    capturing_shortcut: bool,
    modifiers_text: String,
    editor_error: String,
    optical_drives: Vec<String>,
    removable_devices: Vec<RemovableDevice>,
    device_list_error: String,
    registration_status: Vec<String>,
    sort_column: usize,
    sort_descending: bool,
    draft: Macro,
    status: String,
    quit: bool,
    exit_requested: std::sync::Arc<std::sync::atomic::AtomicBool>,
    config_error: Option<String>,
    backup_path: String,
    backup_message: String,
    show_backup: bool,
    extra_features: ExtraFeatures,
    extra_draft: ExtraFeatures,
    extra_error: String,
    show_extra: bool,
    show_power_mouse: bool,
    font_download: Option<std::sync::mpsc::Receiver<Result<Vec<u8>, String>>>,
}
impl App {
    fn new(context: &egui::Context) -> Self {
        let manager = GlobalHotKeyManager::new().expect("hotkey manager");
        let (config, config_error) = match load() {
            Ok(config) => (config, None),
            Err(error) => (
                AppConfig {
                    macros: defaults(),
                    terminals: default_terminals(),
                    alias_file: default_alias_file(),
                    extra_features: ExtraFeatures::default(),
                },
                Some(error),
            ),
        };
        let (tray_event_sender, tray_events) = std::sync::mpsc::channel();
        let mut a = Self {
            pending_tray_action: None,
            tray_events,
            tray_event_sender,
            startup_hide_pending: config.extra_features.start_in_tray,
            startup_hide_at: None,
            main_background: fs::read(background_path("main"))
                .ok()
                .and_then(|bytes| background_texture(context, "main", &bytes).ok()),
            #[cfg(windows)]
            window_handle: windows::Win32::Foundation::HWND::default(),
            #[cfg(windows)]
            taskbar_icon: None,
            macros: config.macros,
            terminals: config.terminals,
            alias_file: config.alias_file,
            extra_features: config.extra_features,
            extra_draft: ExtraFeatures::default(),
            extra_error: String::new(),
            show_extra: false,
            show_power_mouse: false,
            show_terminals: false,
            terminal_draft: Vec::new(),
            alias_file_draft: String::new(),
            terminal_error: String::new(),
            selected_terminal: 0,
            terminal_command: String::new(),
            aliases: Vec::new(),
            alias_filter: String::new(),
            alias_message: String::new(),
            show_aliases: false,
            active_actions: std::sync::Arc::new(std::sync::RwLock::new(HashMap::new())),
            hotkey_error: std::sync::Arc::new(std::sync::Mutex::new(None)),
            _tray: None,
            open_id: tray_icon::menu::MenuId::new("open"),
            quit_id: tray_icon::menu::MenuId::new("quit"),
            edit: None,
            editing: false,
            capturing_shortcut: false,
            modifiers_text: String::new(),
            editor_error: String::new(),
            optical_drives: Vec::new(),
            removable_devices: Vec::new(),
            device_list_error: String::new(),
            registration_status: Vec::new(),
            sort_column: 1,
            sort_descending: false,
            draft: Macro {
                name: String::new(),
                key: "F1".into(),
                modifiers: vec!["Ctrl".into()],
                action: Action::Launch,
                target: String::new(),
                enabled: true,
                scroll_lock: false,
                volume_percent: 5,
                working_directory: String::new(),
                arguments: String::new(),
                focus_existing: false,
                run_as_admin: false,
                alert_enabled: false,
                alert_message: String::new(),
                error_alert_message: String::new(),
            },
            status: String::new(),
            quit: false,
            exit_requested: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            config_error,
            backup_path: "keyforge-backup.json".into(),
            backup_message: String::new(),
            show_backup: false,
            font_download: None,
        };
        HOTKEY_ENGINE.with(|slot| {
            *slot.borrow_mut() = Some(HotkeyEngine {
                context: context.clone(),
                manager,
                registered: Vec::new(),
                macros: Vec::new(),
                statuses: Vec::new(),
                actions: a.active_actions.clone(),
                scroll_on: scroll_lock_on(),
                suspended: false,
                timer_id: 0,
                tray: None,
                extra_features: a.extra_features.clone(),
                last_cursor_move: std::time::Instant::now(),
                cursor_return: None,
                errors: a.hotkey_error.clone(),
            });
        });
        #[cfg(windows)]
        {
            let id = unsafe {
                windows::Win32::UI::WindowsAndMessaging::SetTimer(
                    windows::Win32::Foundation::HWND::default(),
                    0,
                    250,
                    Some(scroll_timer),
                )
            };
            HOTKEY_ENGINE.with(|slot| {
                if let Some(engine) = slot.borrow_mut().as_mut() {
                    engine.timer_id = id;
                }
            });
            if id == 0 {
                a.status = "Could not start Scroll Lock monitoring".into();
            }
        }
        a.tray();
        a.register();
        a
    }
    #[cfg(windows)]
    fn update_taskbar_icon(&mut self) -> Result<(), String> {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            core::PCWSTR,
            Win32::{
                Foundation::{HINSTANCE, LPARAM, WPARAM},
                UI::WindowsAndMessaging::{
                    DestroyIcon, LoadImageW, SendMessageW, HICON, ICON_BIG, IMAGE_ICON,
                    LR_DEFAULTSIZE, LR_LOADFROMFILE, WM_SETICON,
                },
            },
        };
        if self.window_handle.0.is_null() {
            return Err("The app window is unavailable".into());
        }
        let path: Vec<u16> = tray_icon_path()
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        let handle = unsafe {
            LoadImageW(
                HINSTANCE::default(),
                PCWSTR(path.as_ptr()),
                IMAGE_ICON,
                0,
                0,
                LR_LOADFROMFILE | LR_DEFAULTSIZE,
            )
        }
        .map_err(|e| format!("Cannot load taskbar icon: {e}"))?;
        let icon = HICON(handle.0);
        unsafe {
            SendMessageW(
                self.window_handle,
                WM_SETICON,
                WPARAM(ICON_BIG as usize),
                LPARAM(icon.0 as isize),
            );
        }
        if let Some(old) = self.taskbar_icon.replace(icon) {
            let _ = unsafe { DestroyIcon(old) };
        }
        Ok(())
    }
    #[cfg(not(windows))]
    fn update_taskbar_icon(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn tray_menu(&self) -> Menu {
        let menu = Menu::new();
        let open = MenuItem::with_id(self.open_id.clone(), "Open app", true, None);
        let quit = MenuItem::with_id(self.quit_id.clone(), "Exit", true, None);
        let _ = menu.append(&open);
        if self.extra_features.tray_power_mouse {
            let item = MenuItem::with_id(
                "power_mouse",
                format!("Toggle {}", self.extra_features.feature_name),
                true,
                None,
            );
            let _ = menu.append(&item);
        }
        if self.extra_features.tray_shutdown_menu {
            let item = MenuItem::with_id("shutdown_menu", "Open shutdown menu", true, None);
            let _ = menu.append(&item);
        }
        for (enabled, id, label) in [
            (
                self.extra_features.tray_main_background,
                "main_background",
                "Choose main background",
            ),
            (
                self.extra_features.tray_shutdown_background,
                "shutdown_background",
                "Choose shutdown background",
            ),
            (
                self.extra_features.tray_image,
                "tray_image",
                "Choose tray image",
            ),
            (
                self.extra_features.tray_terminals,
                "terminals",
                "Terminal profiles",
            ),
            (
                self.extra_features.tray_backup,
                "backup",
                "Backup / restore",
            ),
        ] {
            if enabled {
                let _ = menu.append(&MenuItem::with_id(id, label, true, None));
            }
        }
        let _ = menu.append(&quit);
        #[cfg(windows)]
        {
            use tray_icon::menu::ContextMenu;
            use windows::Win32::UI::WindowsAndMessaging::{SetMenuDefaultItem, HMENU};
            // The first item is always Open app. Windows renders the default item in bold.
            let _ = unsafe { SetMenuDefaultItem(HMENU(menu.hpopupmenu() as *mut _), 0, 1) };
        }
        menu
    }
    fn update_tray_menu(&self) {
        if let Some(tray) = &self._tray {
            tray.set_menu(Some(Box::new(self.tray_menu())));
        }
    }
    fn tray(&mut self) {
        let menu = self.tray_menu();
        let icon = tray_icon_with_status(self.extra_features.cursor_mover_enabled)
            .expect("valid tray icon");
        self._tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Keyforge hotkeys")
            .with_menu(Box::new(menu))
            .build()
            .ok();
        HOTKEY_ENGINE.with(|slot| {
            if let Some(engine) = slot.borrow_mut().as_mut() {
                engine.tray = self._tray.clone();
            }
        });
    }
    fn register(&mut self) {
        HOTKEY_ENGINE.with(|slot| {
            if let Some(engine) = slot.borrow_mut().as_mut() {
                engine.macros = self.macros.clone();
                engine.scroll_on = scroll_lock_on();
                engine.suspended = false;
                engine.refresh();
                self.registration_status = engine.statuses.clone();
            }
        });
        let errors: Vec<String> = self
            .macros
            .iter()
            .zip(&self.registration_status)
            .filter(|(_, status)| {
                status.starts_with("Unavailable:") || *status == "Invalid shortcut"
            })
            .map(|(item, status)| format!("{}: {}", item.name, status))
            .collect();
        self.status = if errors.is_empty() {
            "Shortcuts registered".into()
        } else {
            errors.join("; ")
        };
    }
    fn config(&self) -> AppConfig {
        AppConfig {
            macros: self.macros.clone(),
            terminals: self.terminals.clone(),
            alias_file: self.alias_file.clone(),
            extra_features: self.extra_features.clone(),
        }
    }
    fn sync_extra_features(&self) {
        HOTKEY_ENGINE.with(|slot| {
            if let Some(engine) = slot.borrow_mut().as_mut() {
                engine.extra_features = self.extra_features.clone();
                engine.last_cursor_move = std::time::Instant::now();
                engine.update_tray_indicator();
            }
        });
    }
    fn apply_changes(&mut self) {
        if !self.capturing_shortcut {
            self.register();
        }
        if let Some(error) = &self.config_error {
            self.status = format!("Settings were not saved: {error}. Fix the file and restart.");
        } else if let Err(error) = save(&self.config()) {
            self.status = error;
        }
    }
    fn refresh_removable_devices(&mut self) {
        match removable_devices() {
            Ok(devices) => {
                self.removable_devices = devices;
                self.device_list_error.clear();
            }
            Err(error) => {
                self.removable_devices.clear();
                self.device_list_error = error;
            }
        }
    }
    fn add(&mut self) {
        self.edit = None;
        self.editing = true;
        self.terminal_command.clear();
        self.modifiers_text = "Ctrl".into();
        self.editor_error.clear();
        self.optical_drives = optical_drives();
        self.refresh_removable_devices();
        self.draft = Macro {
            name: "New macro".into(),
            key: "F1".into(),
            modifiers: vec!["Ctrl".into()],
            action: Action::Launch,
            target: String::new(),
            enabled: true,
            scroll_lock: false,
            volume_percent: 5,
            working_directory: String::new(),
            arguments: String::new(),
            focus_existing: false,
            run_as_admin: false,
            alert_enabled: false,
            alert_message: String::new(),
            error_alert_message: String::new(),
        };
    }
}
impl Drop for App {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some(icon) = self.taskbar_icon.take() {
            use windows::Win32::{
                Foundation::{LPARAM, WPARAM},
                UI::WindowsAndMessaging::{DestroyIcon, SendMessageW, ICON_BIG, WM_SETICON},
            };
            unsafe {
                if !self.window_handle.0.is_null() {
                    SendMessageW(
                        self.window_handle,
                        WM_SETICON,
                        WPARAM(ICON_BIG as usize),
                        LPARAM(0),
                    );
                }
                let _ = DestroyIcon(icon);
            }
        }
        HOTKEY_ENGINE.with(|slot| {
            if let Some(mut engine) = slot.borrow_mut().take() {
                #[cfg(windows)]
                if engine.timer_id != 0 {
                    let _ = unsafe {
                        windows::Win32::UI::WindowsAndMessaging::KillTimer(
                            windows::Win32::Foundation::HWND::default(),
                            engine.timer_id,
                        )
                    };
                }
                engine.clear();
            }
        });
    }
}
impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok(id) = self.tray_events.try_recv() {
            let result = if id == tray_icon::menu::MenuId::new("power_mouse") {
                set_cursor_mover(None)
            } else if id == tray_icon::menu::MenuId::new("shutdown_menu") {
                open_shutdown_menu()
            } else {
                self.show_extra = true;
                self.extra_draft = self.extra_features.clone();
                self.pending_tray_action = Some(id.0.clone());
                continue;
            };
            if let Err(error) = result {
                self.status = error.clone();
                show_macro_alert(error, 10_000, true);
            }
        }
        if let Some(deadline) = self.startup_hide_at {
            if std::time::Instant::now() >= deadline {
                self.startup_hide_at = None;
                if self._tray.is_some() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                }
            } else {
                ctx.request_repaint_after(
                    deadline.saturating_duration_since(std::time::Instant::now()),
                );
            }
        }
        if self.font_download.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        if let Some(receiver) = &self.font_download {
            if let Ok(result) = receiver.try_recv() {
                match result {
                    Ok(data) => {
                        apply_meslo(ctx, data);
                        self.status = "Meslo Nerd Font Mono downloaded and applied".into();
                    }
                    Err(error) => self.status = error,
                }
                self.font_download = None;
            }
        }
        HOTKEY_ENGINE.with(|slot| {
            if let Some(engine) = slot.borrow().as_ref() {
                self.registration_status = engine.statuses.clone();
                if self.extra_features.cursor_mover_enabled
                    != engine.extra_features.cursor_mover_enabled
                {
                    self.extra_features = engine.extra_features.clone();
                    if self.show_extra {
                        self.extra_draft.cursor_mover_enabled =
                            self.extra_features.cursor_mover_enabled;
                    }
                }
            }
        });
        if let Ok(mut error) = self.hotkey_error.lock() {
            if let Some(message) = error.take() {
                self.status = message;
            }
        }
        if self
            .exit_requested
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            self.quit = true;
        }
        while let Ok(ev) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            if ev.id == self.open_id {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            } else if ev.id == self.quit_id {
                self.quit = true;
            }
        }
        while let Ok(event) = tray_icon::TrayIconEvent::receiver().try_recv() {
            if matches!(
                event,
                tray_icon::TrayIconEvent::DoubleClick {
                    button: tray_icon::MouseButton::Left,
                    ..
                }
            ) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        if !self.quit && self._tray.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if self.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
    }

    fn ui(&mut self, root_ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = &root_ui.ctx().clone();
        if self.startup_hide_pending {
            self.startup_hide_pending = false;
            self.startup_hide_at =
                Some(std::time::Instant::now() + std::time::Duration::from_millis(250));
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        if let Some(background) = &self.main_background {
            let rect = root_ui.max_rect();
            root_ui.painter().image(
                background.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            root_ui
                .painter()
                .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(155));
        }
        let panel_fill = if self.main_background.is_some() {
            egui::Color32::TRANSPARENT
        } else {
            root_ui.style().visuals.panel_fill
        };
        egui::Panel::bottom("macro_status_bar")
            .frame(egui::Frame::central_panel(root_ui.style()).fill(panel_fill))
            .show(root_ui, |ui| {
                let total = self.macros.len();
                let active = self
                    .registration_status
                    .iter()
                    .filter(|status| *status == "Registered")
                    .count();
                let problems = self
                    .registration_status
                    .iter()
                    .filter(|status| {
                        status.starts_with("Unavailable:") || *status == "Invalid shortcut"
                    })
                    .count();
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Macros: {total}"));
                    ui.separator();
                    ui.label(format!("Active: {active}"))
                        .on_hover_text("Shortcuts currently registered with Windows");
                    ui.separator();
                    ui.label(format!("Problems: {problems}")).on_hover_text(
                        "Enabled shortcuts that are invalid or could not be registered",
                    );
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::central_panel(root_ui.style()).fill(panel_fill)).show(root_ui, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("Hotkeys");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if colored_icon_button(ui, "Exit app", false).clicked() { self.quit = true; }
                    if ui.button("Extra features").clicked() { self.extra_draft = self.extra_features.clone(); self.extra_error.clear(); self.show_extra = true; }
                });
            });
            ui.label(egui::RichText::new("Manage shortcuts and test their actions.").weak());
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!self.capturing_shortcut, egui::Button::new("+ New macro")).clicked() {
                    self.add()
                }
                if ui.button("Open config folder").clicked() {
                    let result = (|| -> Result<(), String> {
                        let directory = config_path().parent().ok_or("Configuration folder unavailable")?.to_path_buf();
                        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
                        Command::new("explorer.exe").arg(directory).spawn().map_err(|error| error.to_string())?;
                        Ok(())
                    })();
                    if let Err(error) = result { self.status = format!("Cannot open configuration folder: {error}"); }
                }
                if ui.button("Save and reload shortcuts").clicked() {
                    self.apply_changes();
                }
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            let mut delete_index = None;
            let mut changed = false;
            let mut test_index = None;
            // Sort indices, not the underlying macros: registered hotkey IDs refer
            // to their original positions in the configuration.
            let row_values = |i: usize, m: &Macro| -> [String; 6] {
                [if m.enabled { "Enabled" } else { "Disabled" }.into(), m.name.clone(),
                 format!("{}{}{}", if m.scroll_lock { "Scroll Lock: " } else { "" }, if m.modifiers.is_empty() { String::new() } else { format!("{} + ", m.modifiers.join(" + ")) }, m.key),
                 action_label(&m.action, m.volume_percent, &self.extra_features.feature_name), m.target.clone(),
                 self.registration_status.get(i).cloned().unwrap_or_else(|| "Not checked".into())]
            };
            let mut rows: Vec<(usize, [String; 6])> = self.macros.iter().enumerate()
                .map(|(i, m)| (i, row_values(i, m)))
                .collect();
            rows.sort_by(|a, b| {
                let ordering = a.1[self.sort_column].to_lowercase().cmp(&b.1[self.sort_column].to_lowercase());
                if self.sort_descending { ordering.reverse() } else { ordering }
            });
            ui.horizontal(|ui| { ui.strong("Your shortcuts"); ui.label(egui::RichText::new("Click a heading to sort; double-click a row to edit").weak()); });
            ui.add_space(6.0);
            let table_height = (ui.available_height() - 95.0).max(120.0);
            // The suggested proportions add up to 100%, excluding grid gaps.
            // Keep enough width for the buttons when the window is narrow.
            let viewport_width = (ui.available_width() * 0.95 - ui.spacing().scroll.allocated_width()).max(0.0);
            let column_spacing = 12.0;
            let content_width = (viewport_width - 6.0 * column_spacing).max(1000.0);
            let on_width = 42.0;
            let remaining = content_width - on_width;
            let widths = [on_width, remaining * 10.0 / 95.0, remaining * 10.0 / 95.0, remaining * 10.0 / 95.0, remaining * 40.0 / 95.0, remaining * 10.0 / 95.0, remaining * 15.0 / 95.0];
            let table_width = content_width + 6.0 * column_spacing;
            egui::ScrollArea::both().auto_shrink([false, false]).max_height(table_height).show(ui, |ui| {
                ui.set_min_width(table_width);
                egui::Grid::new("macros").striped(true).spacing([column_spacing, 8.0]).min_row_height(28.0).show(ui, |ui| {
                    for (column, heading) in ["On", "Name", "Shortcut", "Action", "Target", "Registration"].iter().enumerate() {
                        ui.allocate_ui_with_layout(egui::vec2(widths[column], 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(widths[column]);
                            let selected = self.sort_column == column;
                            let response = ui.add(egui::Button::new(egui::RichText::new(if selected { format!("{heading}    ") } else { heading.to_string() }).strong()).frame(false));
                            if selected {
                                let center = response.rect.right_center() - egui::vec2(8.0, 0.0);
                                let direction = if self.sort_descending { 1.0 } else { -1.0 };
                                let points = vec![center + egui::vec2(0.0, direction * 3.5), center + egui::vec2(-3.5, -direction * 3.0), center + egui::vec2(3.5, -direction * 3.0)];
                                ui.painter().add(egui::Shape::convex_polygon(points, ui.visuals().text_color(), egui::Stroke::NONE));
                            }
                            if response.clicked() {
                                if selected { self.sort_descending = !self.sort_descending; } else { self.sort_column = column; self.sort_descending = false; }
                            }
                        });
                    }
                    ui.allocate_ui_with_layout(egui::vec2(widths[6], 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_min_width(widths[6]); ui.strong("Actions"); }); ui.end_row();
                    for (i, values) in rows {
                        let m = &mut self.macros[i];
                        let background = ui.painter().add(egui::Shape::Noop);
                        let first = ui.allocate_ui_with_layout(egui::vec2(widths[0], 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(widths[0]);
                            changed |= ui.checkbox(&mut m.enabled, "").changed();
                        }).response.rect;
                        let mut text_rect = egui::Rect::NOTHING;
                        for (column, value) in values.iter().enumerate().skip(1) {
                            let cell = ui.allocate_ui_with_layout(egui::vec2(widths[column], 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_min_width(widths[column]);
                                let text = if column == 5 && (value.starts_with("Unavailable:") || value == "Invalid shortcut") {
                                    egui::RichText::new(value).color(egui::Color32::from_rgb(225, 100, 100))
                                } else { egui::RichText::new(value) };
                                // Truncated egui labels already show their full text on hover.
                                ui.add(egui::Label::new(text).truncate());
                            }).response.rect;
                            text_rect = text_rect.union(cell);
                        }
                        let last = ui.allocate_ui_with_layout(egui::vec2(widths[6], 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(widths[6]);
                            if ui.small_button("Test").clicked() { test_index = Some(i); }
                            if ui.add_enabled(!self.capturing_shortcut, egui::Button::new("Delete").small()).clicked() { delete_index = Some(i); }
                        }).response.rect;
                        let row_rect = first.union(last);
                        let hovered = ui.rect_contains_pointer(row_rect);
                        if hovered {
                            ui.painter().set(background, egui::Shape::rect_filled(row_rect, 2.0, ui.visuals().widgets.hovered.weak_bg_fill));
                        }
                        let response = ui.interact(text_rect, ui.scope_id().with(("edit_row", i)), egui::Sense::click());
                        if response.double_clicked() && !self.capturing_shortcut {
                            self.edit = Some(i); self.editing = true; self.terminal_command.clear(); self.draft = m.clone(); self.modifiers_text = m.modifiers.join(", "); self.editor_error.clear(); self.optical_drives = optical_drives();
                            match removable_devices() { Ok(devices) => { self.removable_devices = devices; self.device_list_error.clear(); }, Err(error) => { self.removable_devices.clear(); self.device_list_error = error; } }
                        }
                        ui.end_row();
                    }
                });
            });
            if let Some(i) = delete_index { self.macros.remove(i); self.editing = false; changed = true; }
            if changed { self.apply_changes(); }
            if let Some(i) = test_index {
                self.status = match trigger(&self.macros[i]) {
                    Ok(()) => format!("Action started: {}. Test the shortcut separately to verify its registration.", self.macros[i].name),
                    Err(error) => error,
                };
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Test runs the action. Press the shortcut to check its registration.").weak());
            ui.label(&self.status);
            if let Some(error) = &self.config_error {
                ui.colored_label(
                    egui::Color32::RED,
                    format!("{error}. Fix the file and restart; changes will not be saved."),
                );
            }
        });
        if self.show_extra {
            let mut open = true;
            egui::Window::new("Extra features")
                .open(&mut open)
                .fixed_size([420.0, 530.0])
                .resizable(false)
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Main background...").clicked()
                                || self.pending_tray_action.as_deref() == Some("main_background")
                            {
                                self.pending_tray_action = None;
                                match choose_background(ctx, "main") {
                                    Ok(Some(texture)) => self.main_background = Some(texture),
                                    Ok(None) => {}
                                    Err(error) => self.extra_error = error,
                                }
                            }
                            if ui.button("Reset").clicked() {
                                match fs::remove_file(background_path("main")) {
                                    Ok(()) => self.main_background = None,
                                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                                        self.main_background = None
                                    }
                                    Err(error) => self.extra_error = error.to_string(),
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Shutdown background...").clicked()
                                || self.pending_tray_action.as_deref()
                                    == Some("shutdown_background")
                            {
                                self.pending_tray_action = None;
                                if let Err(error) = choose_background(ctx, "shutdown") {
                                    self.extra_error = error;
                                }
                            }
                            if ui.button("Reset").clicked() {
                                if let Err(error) = fs::remove_file(background_path("shutdown")) {
                                    if error.kind() != std::io::ErrorKind::NotFound {
                                        self.extra_error = error.to_string();
                                    }
                                }
                            }
                        });
                        let mut start_in_tray = self.extra_features.start_in_tray;
                        let mut tray_shutdown = self.extra_features.tray_shutdown_menu;
                        ui.label("Show in system tray:");
                        for (label, field) in [
                            ("Main background", 0),
                            ("Shutdown background", 1),
                            ("Tray image", 2),
                            ("Terminal profiles", 3),
                            ("Backup / restore", 4),
                        ] {
                            let mut config = self.config();
                            let value = match field {
                                0 => &mut config.extra_features.tray_main_background,
                                1 => &mut config.extra_features.tray_shutdown_background,
                                2 => &mut config.extra_features.tray_image,
                                3 => &mut config.extra_features.tray_terminals,
                                _ => &mut config.extra_features.tray_backup,
                            };
                            if ui.checkbox(value, label).changed() {
                                if let Some(error) = &self.config_error {
                                    self.extra_error = error.clone();
                                } else if let Err(error) = save(&config) {
                                    self.extra_error = error;
                                } else {
                                    self.extra_features = config.extra_features;
                                    self.sync_extra_features();
                                    self.update_tray_menu();
                                }
                            }
                        }
                        if ui
                            .checkbox(&mut tray_shutdown, "Show shutdown menu in tray")
                            .changed()
                        {
                            let mut config = self.config();
                            config.extra_features.tray_shutdown_menu = tray_shutdown;
                            if let Some(error) = &self.config_error {
                                self.extra_error = error.clone();
                            } else if let Err(error) = save(&config) {
                                self.extra_error = error;
                            } else {
                                self.extra_features.tray_shutdown_menu = tray_shutdown;
                                self.sync_extra_features();
                                self.update_tray_menu();
                            }
                        }
                        let mut tray_power = self.extra_features.tray_power_mouse;
                        if ui
                            .checkbox(
                                &mut tray_power,
                                format!("Show {} in tray", self.extra_features.feature_name),
                            )
                            .changed()
                        {
                            let mut config = self.config();
                            config.extra_features.tray_power_mouse = tray_power;
                            if let Some(error) = &self.config_error {
                                self.extra_error = error.clone();
                            } else if let Err(error) = save(&config) {
                                self.extra_error = error;
                            } else {
                                self.extra_features.tray_power_mouse = tray_power;
                                self.sync_extra_features();
                                self.update_tray_menu();
                            }
                        }
                        if ui
                            .checkbox(&mut start_in_tray, "Start minimized to system tray")
                            .changed()
                        {
                            let mut config = self.config();
                            config.extra_features.start_in_tray = start_in_tray;
                            if let Some(error) = &self.config_error {
                                self.extra_error = format!("Cannot save settings: {error}");
                            } else if let Err(error) = save(&config) {
                                self.extra_error = error;
                            } else {
                                self.extra_features.start_in_tray = start_in_tray;
                                self.sync_extra_features();
                                self.extra_error.clear();
                            }
                        }
                        if ui
                            .add_sized([210.0, 26.0], egui::Button::new("Open shutdown menu"))
                            .clicked()
                        {
                            if let Err(error) = open_shutdown_menu() {
                                self.extra_error = error;
                            }
                        }
                        if ui
                            .add_sized(
                                [210.0, 26.0],
                                egui::Button::new(format!(
                                    "{} ({})",
                                    self.extra_features.feature_name,
                                    if self.extra_features.cursor_mover_enabled {
                                        "On"
                                    } else {
                                        "Off"
                                    }
                                )),
                            )
                            .clicked()
                        {
                            self.extra_draft = self.extra_features.clone();
                            self.extra_error.clear();
                            self.show_power_mouse = true;
                        }
                        if ui
                            .add_sized([210.0, 26.0], egui::Button::new("Choose tray image"))
                            .clicked()
                            || self.pending_tray_action.as_deref() == Some("tray_image")
                        {
                            self.pending_tray_action = None;
                            match select_image() {
                                Ok(Some(path)) => {
                                    let result = (|| -> Result<(), String> {
                                        let (_, bytes) = convert_tray_icon(&path)?;
                                        let destination = tray_icon_path();
                                        if let Some(parent) = destination.parent() {
                                            fs::create_dir_all(parent)
                                                .map_err(|e| e.to_string())?;
                                        }
                                        let app_icon = window_icon(&bytes)?;
                                        fs::write(&destination, bytes)
                                            .map_err(|e| format!("Cannot save icon: {e}"))?;
                                        let icon = tray_icon_with_status(
                                            self.extra_features.cursor_mover_enabled,
                                        )?;
                                        self._tray
                                            .as_ref()
                                            .ok_or("Tray icon is unavailable")?
                                            .set_icon(Some(icon))
                                            .map_err(|e| e.to_string())?;
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(
                                            std::sync::Arc::new(app_icon),
                                        )));
                                        self.update_taskbar_icon()?;
                                        Ok(())
                                    })();
                                    match result {
                                        Ok(()) => {
                                            self.extra_error.clear();
                                            self.status = "Tray image saved and applied".into();
                                        }
                                        Err(error) => self.extra_error = error,
                                    }
                                }
                                Ok(None) => {}
                                Err(error) => self.extra_error = error,
                            }
                        }
                        if ui
                            .add_sized([210.0, 26.0], egui::Button::new("Terminal profiles"))
                            .clicked()
                            || self.pending_tray_action.as_deref() == Some("terminals")
                        {
                            self.pending_tray_action = None;
                            self.terminal_draft = self.terminals.clone();
                            self.alias_file_draft = self.alias_file.clone();
                            self.terminal_error.clear();
                            self.show_terminals = true;
                        }
                        if ui
                            .add_sized([210.0, 26.0], egui::Button::new("Backup / restore"))
                            .clicked()
                            || self.pending_tray_action.as_deref() == Some("backup")
                        {
                            self.pending_tray_action = None;
                            self.show_backup = true;
                        }
                    });
                    if !self.extra_error.is_empty() {
                        ui.colored_label(egui::Color32::RED, &self.extra_error);
                    }
                    let footer = egui::Rect::from_min_max(
                        egui::pos2(ui.max_rect().left(), ui.max_rect().bottom() - 28.0),
                        ui.max_rect().right_bottom(),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if colored_icon_button(ui, "Close", false).clicked() {
                                self.show_extra = false;
                                self.show_power_mouse = false;
                            }
                        });
                    });
                });
            if !open {
                self.show_extra = false;
                self.show_power_mouse = false;
            }
        }
        if self.show_power_mouse {
            let mut open = true;
            egui::Window::new(&self.extra_features.feature_name).id(egui::Id::unique("power_mouse_settings")).open(&mut open).default_width(430.0).resizable(false).show(ctx, |ui| {
                ui.label("Feature name");
                ui.text_edit_singleline(&mut self.extra_draft.feature_name);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.extra_draft.cursor_mover_enabled, "Enabled");
                    if self.extra_draft.cursor_mover_enabled { ui.label("(On)"); }
                    self.extra_draft.cursor_period = self.extra_draft.cursor_period.clamp(1, 1440);
                    ui.add(egui::DragValue::new(&mut self.extra_draft.cursor_period).range(1..=1440));
                    egui::ComboBox::from_id_salt("cursor_period_unit").selected_text(match self.extra_draft.cursor_period_unit { TimeUnit::Seconds => "seconds", TimeUnit::Minutes => "minutes" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.extra_draft.cursor_period_unit, TimeUnit::Seconds, "seconds");
                        ui.selectable_value(&mut self.extra_draft.cursor_period_unit, TimeUnit::Minutes, "minutes");
                    });
                    ui.label("Dist.");
                    self.extra_draft.cursor_distance = self.extra_draft.cursor_distance.clamp(1, 100);
                    ui.add(egui::DragValue::new(&mut self.extra_draft.cursor_distance).range(1..=100));
                });
                ui.add_space(8.0);
                ui.separator();
                if !self.extra_error.is_empty() { ui.colored_label(egui::Color32::RED, &self.extra_error); }
                let footer_width = ui.available_width().min(430.0);
                ui.allocate_ui_with_layout(egui::vec2(footer_width, ui.spacing().interact_size.y), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.set_min_width(footer_width);
                        if colored_icon_button(ui, "Close", false).clicked() { self.show_power_mouse = false; }
                    if colored_icon_button(ui, "Save", true).clicked() {
                        if self.extra_draft.feature_name.trim().is_empty() { self.extra_error = "Enter a feature name.".into(); }
                        else if self.extra_draft.cursor_mover_enabled && HOTKEY_ENGINE.with(|slot| slot.borrow().as_ref().is_none_or(|engine| engine.timer_id == 0)) { self.extra_error = "Cursor movement is unavailable because the Windows timer could not start.".into(); }
                        else if let Some(error) = &self.config_error { self.extra_error = format!("Cannot save settings: {error}"); }
                        else {
                            let mut config = self.config();
                            config.extra_features = self.extra_draft.clone();
                            match save(&config) {
                                Ok(()) => { self.extra_features = config.extra_features; self.sync_extra_features(); self.update_tray_menu(); self.show_power_mouse = false; self.status = format!("{} {}", self.extra_features.feature_name, if self.extra_features.cursor_mover_enabled { "enabled" } else { "disabled" }); }
                                Err(error) => self.extra_error = error,
                            }
                        }
                    }
                });
            });
            if !open {
                self.show_power_mouse = false;
            }
        }
        if self.show_terminals {
            let mut open = true;
            egui::Window::new("Terminal profiles").open(&mut open).default_width(650.0).show(ctx, |ui| {
                ui.label("Configure terminals and how they run a command. Include {command} in each argument template.");
                ui.label("DOSKEY alias file:");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.alias_file_draft).desired_width(450.0));
                    if ui.button("Browse...").clicked() {
                        match select_argument_file() { Ok(Some(path)) => self.alias_file_draft = path.to_string_lossy().into_owned(), Ok(None) => {}, Err(error) => self.terminal_error = error }
                    }
                });
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    let mut remove = None;
                    for (i, profile) in self.terminal_draft.iter_mut().enumerate() {
                        ui.separator();
                        ui.horizontal(|ui| { ui.label("Name"); ui.text_edit_singleline(&mut profile.name); if ui.button("Delete").clicked() { remove = Some(i); } });
                        ui.horizontal(|ui| {
                            ui.label("Program"); ui.add(egui::TextEdit::singleline(&mut profile.executable).desired_width(340.0));
                            if ui.button("Browse...").clicked() { match select_program() { Ok(Some(path)) => profile.executable = path.to_string_lossy().into_owned(), Ok(None) => {}, Err(error) => self.terminal_error = error } }
                        });
                        ui.label("Arguments template");
                        ui.add(egui::TextEdit::singleline(&mut profile.arguments_template).desired_width(520.0));
                    }
                    if let Some(i) = remove { self.terminal_draft.remove(i); }
                });
                if !self.terminal_error.is_empty() { ui.colored_label(egui::Color32::RED, &self.terminal_error); }
                ui.horizontal(|ui| {
                    if ui.button("Add terminal").clicked() { self.terminal_draft.push(TerminalProfile { name: "New terminal".into(), executable: String::new(), arguments_template: "{command}".into() }); }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if colored_icon_button(ui, "Close", false).clicked() { self.show_terminals = false; }
                    if colored_icon_button(ui, "Save", true).clicked() {
                        if self.terminal_draft.iter().any(|p| p.name.trim().is_empty() || p.executable.trim().is_empty() || !p.arguments_template.contains("{command}")) {
                            self.terminal_error = "Each profile needs a name, a program and a {command} placeholder.".into();
                        } else if let Some(error) = &self.config_error { self.terminal_error = format!("Cannot save settings: {error}"); }
                        else {
                            let config = AppConfig { macros: self.macros.clone(), terminals: self.terminal_draft.clone(), alias_file: self.alias_file_draft.clone(), extra_features: self.extra_features.clone() };
                            match save(&config) {
                                Ok(()) => { self.terminals = config.terminals; self.alias_file = config.alias_file; self.selected_terminal = 0; self.show_terminals = false; self.status = "Terminal profiles saved".into(); }
                                Err(error) => self.terminal_error = error,
                            }
                        }
                    }
                    });
                });
            });
            if !open {
                self.show_terminals = false;
            }
        }
        if self.show_aliases {
            let mut open = true;
            egui::Window::new("DOSKEY aliases").open(&mut open).default_width(620.0).show(ctx, |ui| {
                ui.label("Select an alias to translate its DOSKEY operators into a CMD command.");
                ui.label("Aliases with parameters or nested aliases can require manual changes.");
                ui.horizontal(|ui| { ui.label("Filter"); ui.text_edit_singleline(&mut self.alias_filter); });
                if !self.alias_message.is_empty() { ui.label(&self.alias_message); }
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    let filter = self.alias_filter.to_lowercase();
                    for (name, body) in &self.aliases {
                        if !name.to_lowercase().contains(&filter) && !body.to_lowercase().contains(&filter) { continue; }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(name).clicked() {
                                match doskey_to_cmd(body) {
                                    Ok(command) => { self.terminal_command = command; self.alias_message = format!("Copied {name}. Review it, then apply a CMD-compatible terminal profile."); self.show_aliases = false; }
                                    Err(error) => { self.terminal_command = body.clone(); self.alias_message = format!("{name}: {error}. Raw text copied to the command field for editing."); }
                                }
                            }
                            ui.label(body);
                        });
                    }
                });
            });
            if !open {
                self.show_aliases = false;
            }
        }
        if self.show_backup {
            let mut open = true;
            egui::Window::new("Backup and restore").open(&mut open).show(ctx, |ui| {
                ui.label("JSON backup path:");
                ui.text_edit_singleline(&mut self.backup_path);
                ui.label("Create backup writes a new file. Restore replaces your current mappings.");
                if ui.button("Create backup").clicked() {
                    use std::io::Write;
                    let result = (|| -> Result<(), String> {
                        let data = serde_json::to_vec_pretty(&self.config()).map_err(|e| e.to_string())?;
                        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(self.backup_path.trim()).map_err(|e| e.to_string())?;
                        file.write_all(&data).map_err(|e| e.to_string())?;
                        Ok(())
                    })();
                    self.backup_message = match result { Ok(()) => "Backup created".into(), Err(e) => format!("Backup failed: {e}") };
                }
                if ui.button("Restore backup (replace current mappings)").clicked() {
                    let result = (|| -> Result<AppConfig, String> {
                        let data = fs::read(self.backup_path.trim()).map_err(|e| e.to_string())?;
                        let config = decode_config(&data)?;
                        if config.macros.iter().any(|m| parse_hotkey(m).is_none()) { return Err("Backup contains an invalid shortcut".into()); }
                        if self.config_error.is_some() { return Err("Current configuration could not be read; fix it before restoring".into()); }
                        save(&config)?;
                        Ok(config)
                    })();
                    match result {
                        Ok(config) => { self.macros = config.macros; self.terminals = config.terminals; self.alias_file = config.alias_file; self.extra_features = config.extra_features; self.sync_extra_features(); self.update_tray_menu(); self.editing = false; self.register(); self.backup_message = format!("Restored. {}", self.status); }
                        Err(e) => self.backup_message = format!("Restore failed: {e}"),
                    }
                }
                ui.label(&self.backup_message);
            });
            if !open {
                self.show_backup = false;
            }
        }
        if self.editing && self.capturing_shortcut {
            let event = ctx.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key,
                        physical_key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } => Some((physical_key.unwrap_or(*key), *modifiers)),
                    _ => None,
                })
            });
            if let Some((key, modifiers)) = event {
                let mut name = format!("{key:?}");
                if name == "Escape" {
                    name = "Esc".into();
                }
                let mut captured = Vec::new();
                #[cfg(windows)]
                let alt_gr = unsafe {
                    use windows::Win32::UI::Input::KeyboardAndMouse::{
                        GetAsyncKeyState, VK_CONTROL, VK_RMENU,
                    };
                    GetAsyncKeyState(VK_RMENU.0 as i32) < 0
                        && (modifiers.ctrl || GetAsyncKeyState(VK_CONTROL.0 as i32) < 0)
                };
                #[cfg(not(windows))]
                let alt_gr = false;
                if alt_gr {
                    captured.push("AltGr".to_owned());
                } else if modifiers.ctrl {
                    captured.push("Ctrl".to_owned());
                }
                if !alt_gr && modifiers.alt {
                    captured.push("Alt".to_owned());
                }
                if modifiers.shift {
                    captured.push("Shift".to_owned());
                }
                #[cfg(windows)]
                unsafe {
                    use windows::Win32::UI::Input::KeyboardAndMouse::{
                        GetAsyncKeyState, VK_LWIN, VK_RWIN,
                    };
                    if GetAsyncKeyState(VK_LWIN.0 as i32) < 0
                        || GetAsyncKeyState(VK_RWIN.0 as i32) < 0
                    {
                        captured.push("Win".to_owned());
                    }
                }
                let mut candidate = self.draft.clone();
                candidate.key = name;
                candidate.modifiers = captured;
                if parse_hotkey(&candidate).is_some() {
                    self.draft.key = candidate.key;
                    self.draft.modifiers = candidate.modifiers;
                    self.modifiers_text = self.draft.modifiers.join(", ");
                    self.editor_error.clear();
                    self.capturing_shortcut = false;
                    self.register();
                } else {
                    self.editor_error = "That key is not supported. Try a letter, F1-F12, Escape, Space, Tab, or Delete.".into();
                }
            }
        }
        if self.editing {
            let mut open = true;
            egui::Window::new("Macro setup")
                .open(&mut open)
                .default_width(620.0)
                .min_width(620.0)
                .max_width(620.0)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
                    // Reserve space for the title bar and action buttons, while
                    // allowing the form to grow with the main window.
                    let form_height = (ctx.content_rect().height() - 115.0).max(120.0);
                    egui::ScrollArea::vertical().max_height(form_height).auto_shrink([false, true]).show(ui, |ui| {
                    ui.set_max_width(580.0);
                    ui.label("Name");
                    ui.add(egui::TextEdit::singleline(&mut self.draft.name).desired_width(500.0));
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    if self.capturing_shortcut {
                        ui.label("Press your shortcut now. Shortcuts are temporarily paused.");
                        if ui.button("Cancel capture").clicked() { self.capturing_shortcut = false; self.register(); }
                    } else if ui.button("Record shortcut").clicked() {
                        self.capturing_shortcut = true;
                        self.editor_error.clear();
                        HOTKEY_ENGINE.with(|slot| { if let Some(engine) = slot.borrow_mut().as_mut() { engine.suspended = true; engine.clear(); } });
                        ctx.memory_mut(|memory| { if let Some(id) = memory.focused() { memory.surrender_focus(id); } });
                    }
                    ui.label("Key: A-Z, F1-F12, Esc, Space, Tab, Delete");
                    ui.text_edit_singleline(&mut self.draft.key);
                    ui.label("Modifiers, comma separated: Ctrl, Alt, AltGr, Shift, Win, RCtrl");
                    ui.label(egui::RichText::new("Windows registers AltGr as Ctrl+Alt; it can conflict with Ctrl+Alt shortcuts.").weak());
                    if ui.text_edit_singleline(&mut self.modifiers_text).changed() {
                        self.draft.modifiers = self.modifiers_text.split(',')
                            .map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect();
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    egui::ComboBox::from_label("Action")
                        .selected_text(action_label(&self.draft.action, self.draft.volume_percent, &self.extra_features.feature_name))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.draft.action,
                                Action::Launch,
                                "Launch program",
                            );
                            ui.selectable_value(
                                &mut self.draft.action,
                                Action::VolumeUp,
                                "Volume up",
                            );
                            ui.selectable_value(
                                &mut self.draft.action,
                                Action::VolumeDown,
                                "Volume down",
                            );
                            ui.selectable_value(&mut self.draft.action, Action::Mute, "Mute");
                            ui.selectable_value(&mut self.draft.action, Action::VolumeIncreaseFivePercent, "Increase volume by percentage");
                            ui.selectable_value(&mut self.draft.action, Action::VolumeDecreaseFivePercent, "Decrease volume by percentage");
                            ui.selectable_value(&mut self.draft.action, Action::EmptyRecycleBin, "Empty Recycle Bin");
                            ui.selectable_value(&mut self.draft.action, Action::EjectDrive, "Eject optical drive");
                            ui.selectable_value(&mut self.draft.action, Action::SafelyRemoveDevice, "Safely remove hotplug device");
                            ui.selectable_value(&mut self.draft.action, Action::EnvironmentVariables, "Open environment variables editor");
                            ui.selectable_value(&mut self.draft.action, Action::ShutdownMenu, "Open shutdown menu");
                            ui.selectable_value(&mut self.draft.action, Action::ToggleCursorMover, format!("Toggle {}", self.extra_features.feature_name));
                        });
                    if self.draft.action == Action::Launch {
                        ui.add_space(6.0);
                        ui.label("Terminal profile (optional)");
                        let selected = self.terminals.get(self.selected_terminal).map(|p| p.name.as_str()).unwrap_or("No profiles configured");
                        egui::ComboBox::from_id_salt("terminal_profile").selected_text(selected).show_ui(ui, |ui| {
                            for (i, profile) in self.terminals.iter().enumerate() { ui.selectable_value(&mut self.selected_terminal, i, &profile.name); }
                        });
                        ui.label("Command to run in terminal");
                        ui.add(egui::TextEdit::singleline(&mut self.terminal_command).desired_width(500.0));
                        ui.horizontal(|ui| {
                            if ui.button("Browse DOSKEY aliases").clicked() {
                                match read_aliases(&self.alias_file) { Ok(aliases) => { self.aliases = aliases; self.alias_filter.clear(); self.alias_message.clear(); self.show_aliases = true; }, Err(error) => self.editor_error = error }
                            }
                            if ui.button("Apply terminal profile").clicked() {
                                if let Some(profile) = self.terminals.get(self.selected_terminal) {
                                    if self.terminal_command.trim().is_empty() { self.editor_error = "Enter a terminal command first.".into(); }
                                    else if !profile.arguments_template.contains("{command}") { self.editor_error = "Profile template needs {command}.".into(); }
                                    else { self.draft.target = profile.executable.clone(); self.draft.arguments = profile.arguments_template.replace("{command}", self.terminal_command.trim()); self.draft.focus_existing = false; self.editor_error.clear(); }
                                } else { self.editor_error = "Add a terminal profile first.".into(); }
                            }
                        });
                        ui.label(egui::RichText::new("Applying a profile fills the program and arguments below. Review quoting and nested aliases.").weak());
                        ui.add_space(6.0);
                        ui.label("Program executable");
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.draft.target).desired_width(360.0));
                            if ui.button("Browse...").clicked() {
                                match select_program() { Ok(Some(path)) => self.draft.target = path.to_string_lossy().into_owned(), Ok(None) => {}, Err(error) => self.editor_error = error }
                            }
                        });
                        ui.label("Arguments (optional; quote paths containing spaces)");
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.draft.arguments).desired_width(260.0));
                            if ui.button("Choose argument file...").clicked() {
                                match select_argument_file() {
                                    Ok(Some(path)) => {
                                        if !self.draft.arguments.trim().is_empty() { self.draft.arguments.push(' '); }
                                        self.draft.arguments.push_str(&format!("\"{}\"", path.display()));
                                    }
                                    Ok(None) => {}, Err(error) => self.editor_error = error,
                                }
                            }
                        });
                        ui.checkbox(&mut self.draft.run_as_admin, "Run as administrator (Windows will ask for approval)");
                        ui.add_enabled_ui(!self.draft.run_as_admin, |ui| { ui.checkbox(&mut self.draft.focus_existing, "Focus an existing window before launching"); });
                        if self.draft.run_as_admin { ui.label(egui::RichText::new("Administrator launch always starts a new process.").weak()); }
                        ui.label(egui::RichText::new("Arguments apply only when launching a new process.").weak());
                        ui.label("Starting folder (optional; terminals default to your user profile)");
                        ui.add(egui::TextEdit::singleline(&mut self.draft.working_directory).desired_width(500.0));
                    }
                    if matches!(self.draft.action, Action::VolumeIncreaseFivePercent | Action::VolumeDecreaseFivePercent) {
                        self.draft.volume_percent = self.draft.volume_percent.clamp(1, 100);
                        ui.add(egui::Slider::new(&mut self.draft.volume_percent, 1..=100).text("percentage points"));
                    }
                    if matches!(self.draft.action, Action::ToggleCursorMover | Action::EnableCursorMover | Action::DisableCursorMover) {
                        egui::ComboBox::from_label("Feature mode")
                            .selected_text(match self.draft.action {
                                Action::ToggleCursorMover => "Toggle on/off",
                                Action::EnableCursorMover => "Turn on",
                                _ => "Turn off",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.draft.action, Action::ToggleCursorMover, "Toggle on/off");
                                ui.selectable_value(&mut self.draft.action, Action::EnableCursorMover, "Turn on");
                                ui.selectable_value(&mut self.draft.action, Action::DisableCursorMover, "Turn off");
                            });
                    }
                    if self.draft.action == Action::EjectDrive {
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_label("Optical drive").selected_text(if self.draft.target.is_empty() { "Select a drive" } else { &self.draft.target }).show_ui(ui, |ui| {
                                for drive in &self.optical_drives { ui.selectable_value(&mut self.draft.target, drive.clone(), drive); }
                            });
                            if ui.button("Refresh drives").clicked() { self.optical_drives = optical_drives(); }
                        });
                        if self.optical_drives.is_empty() { ui.label("No optical drives detected. Connect one and select Refresh drives."); }
                    }
                    if self.draft.action == Action::SafelyRemoveDevice {
                        let selected = self.removable_devices.iter().find(|d| d.id == self.draft.target).map(|d| d.name.clone()).unwrap_or_else(|| "Select a connected device".into());
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_label("Device").selected_text(selected).show_ui(ui, |ui| {
                                for device in &self.removable_devices {
                                    ui.selectable_value(&mut self.draft.target, device.id.clone(), format!("{} ({})", device.name, device.id));
                                }
                            });
                            if ui.button("Refresh devices").clicked() { self.refresh_removable_devices(); }
                        });
                        if !self.device_list_error.is_empty() { ui.colored_label(egui::Color32::RED, &self.device_list_error); }
                        else if self.removable_devices.is_empty() { ui.label("No removable devices detected."); }
                        ui.label("Test action requests safe removal immediately; Windows may refuse if the device is in use.");
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.checkbox(&mut self.draft.enabled, "Enabled");
                    ui.checkbox(&mut self.draft.scroll_lock, "Only while Scroll Lock is on");
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.draft.alert_enabled, "Show success alert");
                    if self.draft.alert_enabled {
                        ui.label("Success message (optional)");
                        ui.add(egui::TextEdit::multiline(&mut self.draft.alert_message).desired_width(500.0).desired_rows(2).hint_text("Leave empty to show the macro name and action"));
                        if matches!(self.draft.action, Action::ToggleCursorMover | Action::EnableCursorMover | Action::DisableCursorMover) {
                            ui.label(egui::RichText::new("Use ${state} for enabled or disabled.").weak());
                        }
                    }
                    ui.add_space(6.0);
                    ui.label("Error message (optional; errors always show an alert)");
                    ui.add(egui::TextEdit::multiline(&mut self.draft.error_alert_message).desired_width(500.0).desired_rows(2).hint_text("Leave empty for the error, or use ${error} in a custom message"));
                    ui.add_space(8.0);
                    });
                    ui.separator();
                    if !self.editor_error.is_empty() { ui.colored_label(egui::Color32::RED, &self.editor_error); }
                    ui.horizontal(|ui| {
                        if ui.button("Test action").clicked() {
                            self.editor_error = match trigger(&self.draft) {
                                Ok(()) => "Action started. Test the shortcut separately.".into(),
                                Err(error) => error,
                            };
                        }
                        if ui.add_enabled(!self.capturing_shortcut, egui::Button::new("Save macro")).clicked() {
                            if self.draft.name.trim().is_empty() || parse_hotkey(&self.draft).is_none() || (matches!(self.draft.action, Action::Launch | Action::EjectDrive | Action::SafelyRemoveDevice) && self.draft.target.trim().is_empty()) {
                                self.editor_error = "Enter a name, a valid key and modifiers, and a program path for launch actions.".into();
                                return;
                            }
                            if let Some(i) = self.edit.take() {
                                self.macros[i] = self.draft.clone()
                            } else {
                                self.macros.push(self.draft.clone())
                            }
                            self.apply_changes();
                            self.draft.name.clear();
                            self.editing = false;
                        }
                        if ui.button("Cancel").clicked() {
                            if self.capturing_shortcut { self.capturing_shortcut = false; self.register(); }
                            self.edit = None;
                            self.draft.name.clear();
                            self.editing = false;
                        }
                    });
                });
            if !open {
                if self.capturing_shortcut {
                    self.capturing_shortcut = false;
                    self.register();
                }
                self.edit = None;
                self.editing = false;
                self.draft.name.clear();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_error_alert_omits_target_path() {
        let item = defaults().remove(0);
        let message =
            public_hotkey_error(&item, r"Could not start C:\Apps\firefox.exe: access denied");
        assert_eq!(message, "Could not start program: access denied");
    }

    #[test]
    fn error_alert_includes_name_action_and_custom_message_without_target() {
        let mut item = defaults().remove(0);
        let error = r"Could not start C:\Apps\firefox.exe: access denied";
        let default = error_alert_message(&item, error);
        assert!(default.contains(&item.name));
        assert!(default.contains("Launch program"));
        assert!(!default.contains(r"C:\Apps"));
        item.error_alert_message = "Problem: ${error}".into();
        assert!(error_alert_message(&item, error)
            .contains("Problem: Could not start program: access denied"));
    }

    #[test]
    fn alert_state_is_replaced_only_when_available() {
        assert_eq!(
            format_alert_message("Cursor: ${state}", Some(true)),
            "Cursor: enabled"
        );
        assert_eq!(
            format_alert_message("Cursor: ${state}", Some(false)),
            "Cursor: disabled"
        );
        assert_eq!(
            format_alert_message("Cursor: ${state}", None),
            "Cursor: ${state}"
        );
    }

    #[test]
    fn feature_action_labels_follow_the_configured_name() {
        assert_eq!(
            action_label(&Action::ToggleCursorMover, 5, "Keep awake"),
            "Toggle Keep awake"
        );
        assert_eq!(
            action_label(&Action::DisableCursorMover, 5, "Keep awake"),
            "Turn Keep awake off"
        );
    }

    #[test]
    fn altgr_registers_as_ctrl_plus_alt() {
        let mut item = defaults().remove(0);
        item.modifiers = vec!["AltGr".into()];
        let hotkey = parse_hotkey(&item).unwrap();
        assert!(hotkey.mods.contains(Modifiers::CONTROL | Modifiers::ALT));
    }

    #[test]
    fn previous_cursor_period_remains_in_minutes() {
        let settings: ExtraFeatures =
            serde_json::from_str(r#"{"cursor_mover_enabled":true,"cursor_period_minutes":12}"#)
                .unwrap();
        assert_eq!(settings.cursor_period, 12);
        assert_eq!(settings.cursor_period_unit, TimeUnit::Minutes);
    }

    #[test]
    fn doskey_operators_become_cmd_operators() {
        assert_eq!(
            doskey_to_cmd(r#"cd /d "%devHome%\mypplus" $T ziggity"#).unwrap(),
            r#"cd /d "%devHome%\mypplus"  &  ziggity"#
        );
        assert_eq!(
            doskey_to_cmd("echo one $B findstr one $G out.txt").unwrap(),
            "echo one | findstr one > out.txt"
        );
    }

    #[test]
    fn doskey_parameters_are_not_silently_converted() {
        assert!(doskey_to_cmd("tool $*").is_err());
        assert!(doskey_to_cmd("tool $1").is_err());
    }

    #[test]
    fn legacy_backups_gain_default_terminal_settings() {
        let data = serde_json::to_vec(&defaults()).unwrap();
        let config = decode_config(&data).unwrap();
        assert_eq!(config.macros.len(), defaults().len());
        assert!(config
            .terminals
            .iter()
            .any(|profile| profile.name == "Command Prompt"));
        let round_trip = decode_config(&serde_json::to_vec(&config).unwrap()).unwrap();
        assert_eq!(round_trip.alias_file, default_alias_file());
        assert!(!round_trip.extra_features.cursor_mover_enabled);
        assert_eq!(round_trip.extra_features.cursor_period, 5);
        assert_eq!(round_trip.extra_features.cursor_distance, 2);
    }
}

fn open_shutdown_menu() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    Command::new(exe)
        .arg("--shutdown-menu")
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Cannot open shutdown menu: {error}"))
}

struct ShutdownMenu {
    icons: Vec<Option<egui::TextureHandle>>,
    background: Option<egui::TextureHandle>,
    error: String,
}

impl ShutdownMenu {
    fn new(ctx: &egui::Context) -> Self {
        let files: [&[u8]; 8] = [
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-0")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-1")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-2")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-3")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-4")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-5")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-6")),
            include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-7")),
        ];
        let icons = files
            .iter()
            .enumerate()
            .map(|(i, bytes)| {
                let image = image::load_from_memory(bytes).ok()?.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                Some(ctx.load_texture(
                    format!("power_icon_{i}"),
                    egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                    Default::default(),
                ))
            })
            .collect();
        Self {
            icons,
            background: background_texture(
                ctx,
                "shutdown-background",
                &fs::read(background_path("shutdown")).unwrap_or_else(|_| {
                    include_bytes!(concat!(env!("OUT_DIR"), "/power-resource-8")).to_vec()
                }),
            )
            .ok(),
            error: String::new(),
        }
    }

    fn execute(&mut self, index: usize, ctx: &egui::Context) {
        let result = match index {
            0 => Command::new("shutdown.exe").args(["/s", "/t", "5"]).spawn(),
            1 => Command::new("shutdown.exe").args(["/r", "/t", "5"]).spawn(),
            2 => Command::new("shutdown.exe").arg("/l").spawn(),
            3 => Command::new("tsdiscon.exe").spawn(),
            4 => Command::new("rundll32.exe")
                .args(["user32.dll,LockWorkStation"])
                .spawn(),
            5 => Command::new("rundll32.exe")
                .args(["powrprof.dll,SetSuspendState", "0,0,0"])
                .spawn(),
            6 => Command::new("shutdown.exe").arg("/h").spawn(),
            _ => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        };
        match result {
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(error) => self.error = format!("Could not start action: {error}"),
        }
    }
}

impl eframe::App for ShutdownMenu {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let keys = [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
            egui::Key::Num7,
        ];
        for (i, key) in keys.iter().enumerate() {
            if ctx.input(|input| input.key_pressed(*key)) {
                self.execute(i, &ctx);
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.execute(7, &ctx);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(0))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                if let Some(background) = &self.background {
                    ui.painter().image(
                        background.id(),
                        rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    ui.painter()
                        .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(65));
                }
                let names = [
                    "Shutdown",
                    "Restart",
                    "Logoff",
                    "Switch user",
                    "Lock",
                    "Sleep",
                    "Hibernate",
                    "Exit",
                ];
                let cell = egui::vec2(rect.width() / 3.0, 84.0);
                for (i, name) in names.iter().enumerate() {
                    let column = if i == 7 { 2 } else { i % 3 };
                    let row = if i == 7 { 2 } else { i / 3 };
                    let cell_rect = egui::Rect::from_min_size(
                        rect.min + egui::vec2(column as f32 * cell.x, row as f32 * cell.y),
                        cell,
                    );
                    let response = ui.interact(
                        cell_rect,
                        egui::Id::unique(("power_action", i)),
                        egui::Sense::click(),
                    );
                    if response.hovered() {
                        ui.painter().rect_filled(
                            cell_rect.shrink(2.0),
                            5.0,
                            egui::Color32::from_white_alpha(30),
                        );
                    }
                    let painter = ui.painter();
                    let key = if i < 7 {
                        (i + 1).to_string()
                    } else {
                        "Esc".into()
                    };
                    painter.text(
                        cell_rect.left_top() + egui::vec2(4.0, 2.0),
                        egui::Align2::LEFT_TOP,
                        key,
                        egui::FontId::proportional(12.0),
                        egui::Color32::WHITE,
                    );
                    let icon_rect = egui::Rect::from_center_size(
                        egui::pos2(cell_rect.center().x, cell_rect.top() + 34.0),
                        egui::vec2(48.0, 48.0),
                    );
                    if let Some(Some(icon)) = self.icons.get(i) {
                        painter.image(
                            icon.id(),
                            icon_rect,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    } else {
                        let colors = [
                            egui::Color32::from_rgb(180, 30, 45),
                            egui::Color32::from_rgb(25, 140, 70),
                            egui::Color32::from_rgb(10, 110, 170),
                            egui::Color32::from_rgb(0, 145, 190),
                            egui::Color32::from_rgb(200, 150, 25),
                            egui::Color32::from_rgb(90, 45, 160),
                            egui::Color32::from_rgb(90, 45, 160),
                            egui::Color32::DARK_GRAY,
                        ];
                        let symbols = ["O", "R", ">", "<>", "#", "zZ", "Zz", "X"];
                        painter.rect_filled(icon_rect, 4.0, colors[i]);
                        painter.text(
                            icon_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            symbols[i],
                            egui::FontId::proportional(27.0),
                            egui::Color32::WHITE,
                        );
                    }
                    painter.text(
                        egui::pos2(cell_rect.center().x, cell_rect.top() + 64.0),
                        egui::Align2::CENTER_TOP,
                        name,
                        egui::FontId::proportional(13.0),
                        egui::Color32::WHITE,
                    );
                    if response.clicked() {
                        self.execute(i, &ctx);
                    }
                }
                if !self.error.is_empty() {
                    ui.painter().text(
                        rect.left_bottom() - egui::vec2(-4.0, 4.0),
                        egui::Align2::LEFT_BOTTOM,
                        &self.error,
                        egui::FontId::proportional(11.0),
                        egui::Color32::LIGHT_RED,
                    );
                }
            });
    }
}

fn run_shutdown_menu() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([270.0, 280.0])
            .with_resizable(false)
            .with_icon(initial_window_icon()),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Shutdown menu",
        options,
        Box::new(|cc| Ok(Box::new(ShutdownMenu::new(&cc.egui_ctx)))),
    );
}

fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--shutdown-menu")
    {
        run_shutdown_menu();
        return;
    }
    let start_in_tray = load()
        .map(|config| config.extra_features.start_in_tray)
        .unwrap_or(false);
    let opt = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(initial_window_icon())
            .with_visible(!start_in_tray)
            .with_inner_size([1250.0, 720.0])
            .with_resizable(false)
            .with_maximize_button(true),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Keyforge",
        opt,
        Box::new(|cc| {
            let mut app = App::new(&cc.egui_ctx);
            let actions = app.active_actions.clone();
            let errors = app.hotkey_error.clone();
            let hotkey_context = cc.egui_ctx.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state != HotKeyState::Pressed {
                    return;
                }
                let item = actions
                    .read()
                    .ok()
                    .and_then(|actions| actions.get(&event.id).cloned());
                if let Some(item) = item {
                    if item.scroll_lock && !scroll_lock_on() {
                        return;
                    }
                    if let Err(error) = trigger(&item) {
                        show_macro_alert(error_alert_message(&item, &error), 10_000, true);
                        if let Ok(mut message) = errors.lock() {
                            *message = Some(error);
                        }
                    }
                    hotkey_context.request_repaint();
                }
            }));
            match cached_font() {
                Some(data) => apply_meslo(&cc.egui_ctx, data),
                None => app.font_download = Some(start_font_download()),
            }
            #[cfg(windows)]
            {
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                if let Ok(handle) = cc.window_handle() {
                    if let RawWindowHandle::Win32(handle) = handle.as_raw() {
                        let hwnd = handle.hwnd.get();
                        app.window_handle =
                            windows::Win32::Foundation::HWND(hwnd as *mut std::ffi::c_void);
                        if tray_icon_path().is_file() {
                            if let Err(error) = app.update_taskbar_icon() {
                                app.status = error;
                            }
                        }
                        let show_window = move || unsafe {
                            use windows::Win32::{
                                Foundation::HWND,
                                UI::WindowsAndMessaging::{
                                    SetForegroundWindow, ShowWindow, SW_RESTORE,
                                },
                            };
                            let window = HWND(hwnd as *mut std::ffi::c_void);
                            let _ = ShowWindow(window, SW_RESTORE);
                            let _ = SetForegroundWindow(window);
                        };
                        let menu_context = cc.egui_ctx.clone();
                        let exit_requested = app.exit_requested.clone();
                        let open_id = app.open_id.clone();
                        let quit_id = app.quit_id.clone();
                        let tray_event_sender = app.tray_event_sender.clone();
                        tray_icon::menu::MenuEvent::set_event_handler(Some(std::sync::Arc::new(
                            move |event: tray_icon::menu::MenuEvent| {
                                if event.id == open_id || event.id == quit_id {
                                    if event.id == quit_id {
                                        exit_requested
                                            .store(true, std::sync::atomic::Ordering::Relaxed);
                                    }
                                    show_window();
                                    menu_context
                                        .send_viewport_cmd(egui::ViewportCommand::Visible(true));
                                    menu_context.request_repaint();
                                } else {
                                    if event.id != tray_icon::menu::MenuId::new("power_mouse")
                                        && event.id != tray_icon::menu::MenuId::new("shutdown_menu")
                                    {
                                        show_window();
                                        menu_context.send_viewport_cmd(
                                            egui::ViewportCommand::Visible(true),
                                        );
                                    }
                                    let _ = tray_event_sender.send(event.id);
                                    menu_context.request_repaint();
                                }
                            },
                        )));
                        let tray_context = cc.egui_ctx.clone();
                        tray_icon::TrayIconEvent::set_event_handler(Some(
                            move |event: tray_icon::TrayIconEvent| {
                                if matches!(
                                    event,
                                    tray_icon::TrayIconEvent::DoubleClick {
                                        button: tray_icon::MouseButton::Left,
                                        ..
                                    }
                                ) {
                                    show_window();
                                    tray_context
                                        .send_viewport_cmd(egui::ViewportCommand::Visible(true));
                                    tray_context.request_repaint();
                                }
                            },
                        ));
                    }
                }
            }
            Ok(Box::new(app))
        }),
    );
}
