//! Settings → Plugins: the tweaks ported from Equicord's plugins. Each one
//! with a switch is kept in `layout.json` by its Equicord name, and set in
//! yapfast-core's [`yapfast_core::plugins`] or on the `Plugins` global the
//! interface reads. ClearURLs is the Messages page's own switch. Themes
//! lays the colours of Discord CSS themes over Yapfast's; see
//! [`super::css_themes`].

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use slint::{ComponentHandle, ModelRc, VecModel};
use yapfast_core::plugins::{self, Plugin};

use super::{Adapter, Layout, PluginRow, Plugins, YapfastWindow, css_themes, theme};

/// What a plugin is in Yapfast.
enum Port {
    /// A switch, on unless turned off.
    Toggle,
    /// Yapfast does it anyway, or has its own setting, which `note` names.
    BuiltIn(&'static str),
}

struct Entry {
    id: &'static str,
    description: &'static str,
    port: Port,
}

const PORTED: &[Entry] = &[
    Entry {
        id: "MessageLogger",
        description: "Deleted messages stay, greyed and marked deleted, and edited ones keep what they said before above them, while Yapfast runs. Your own deletions still go.",
        port: Port::Toggle,
    },
    Entry {
        id: "VolumeBooster",
        description: "People's and streams' volume sliders go up to 400% instead of 200%.",
        port: Port::Toggle,
    },
    Entry {
        id: "FixImagesQuality",
        description: "The image viewer opens PNG and JPEG files at their original resolution rather than Discord's scaled copy.",
        port: Port::Toggle,
    },
    Entry {
        id: "BlurNSFW",
        description: "Pictures and videos in age-restricted channels show covered, like spoilers, until clicked.",
        port: Port::Toggle,
    },
    Entry {
        id: "FullVCPFP",
        description: "In a call, someone without a camera shows their profile picture big, the full height of their tile.",
        port: Port::Toggle,
    },
    Entry {
        id: "CallTimer",
        description: "The voice panel shows how long you've been in the call.",
        port: Port::Toggle,
    },
    Entry {
        id: "ClearURLs",
        description: "Takes tracking tags like utm_source and fbclid out of links you send. The same switch as Messages → Remove tracking from links.",
        port: Port::Toggle,
    },
    Entry {
        id: "Themes",
        description: "Discord CSS themes from your themes folder, each with its own switch below. Yapfast takes their colours; their pictures, fonts and layout changes don't apply.",
        port: Port::Toggle,
    },
    Entry {
        id: "NoTrack",
        description: "Yapfast sends Discord no analytics, metrics or crash reports.",
        port: Port::BuiltIn("Always"),
    },
    Entry {
        id: "DisableCallIdle",
        description: "Yapfast never leaves a DM call on its own when you're the only one in it.",
        port: Port::BuiltIn("Always"),
    },
    Entry {
        id: "GameActivityToggle",
        description: "Sharing the game you play is a switch of its own.",
        port: Port::BuiltIn("Settings → Game activity"),
    },
    Entry {
        id: "Experiments",
        description: "Copy ID for servers, channels and people is Developer Mode.",
        port: Port::BuiltIn("Settings → Advanced"),
    },
];

/// Those in Equicord's list that aren't ported yet.
const MISSING: &[&str] = &[
    "AdvancedPermissions",
    "BetterBlockedUsers",
    "BetterFolders",
    "BetterSettings",
    "BetterUploadButton",
    "BetterYouTubeEmbeds",
    "BiggerStreamPreview",
    "BypassStatus",
    "CursorBuddy",
    "CustomCommands",
    "CustomRPC",
    "Decor",
    "DownloadAllAttachments",
    "Dragify",
    "ExportMessages",
    "FakeProfileThemes",
    "FavoriteAnything",
    "FavoriteEmojiFirst",
    "FileUpload",
    "FixFileExtensions",
    "FixSpotifyEmbeds",
    "FontLoader",
    "FriendCodes",
    "FriendInvites",
    "FriendshipRanks",
    "Ghosted",
    "GitHubRepos",
    "HomeTyping",
    "HopOn",
];

/// A switch's state, as `layout.json` keeps it: on unless turned off.
fn on(kept: &BTreeMap<String, bool>, id: &str) -> bool {
    kept.get(id).copied().unwrap_or(true)
}

/// The yapfast-core switch `id` names, for those that have one.
fn core_plugin(id: &str) -> Option<Plugin> {
    Some(match id {
        "MessageLogger" => Plugin::MessageLogger,
        "VolumeBooster" => Plugin::VolumeBooster,
        "FixImagesQuality" => Plugin::FixImagesQuality,
        "BlurNSFW" => Plugin::BlurNsfw,
        _ => return None,
    })
}

impl Layout {
    /// Sets every switch where it acts and shows the page's rows. Runs
    /// before the volumes kept are set, so boosted ones survive.
    pub(super) fn apply_plugins(&self, window: &YapfastWindow) {
        for entry in PORTED {
            if matches!(entry.port, Port::Toggle) {
                set(window, entry.id, on(&self.plugins, entry.id), false);
            }
        }
        show(window, &self.plugins);
    }
}

/// Turns plugin `id` on or off where it acts. `interactive` is a flip in
/// Settings, which ClearURLs saves through the Messages page's switch.
fn set(window: &YapfastWindow, id: &str, enabled: bool, interactive: bool) {
    if let Some(plugin) = core_plugin(id) {
        plugins::set(plugin, enabled);
    }
    let global = window.global::<Plugins>();
    match id {
        "VolumeBooster" => global.set_volume_maximum(if enabled { 400 } else { 200 }),
        "FullVCPFP" => global.set_full_vc_pfp(enabled),
        "CallTimer" => global.set_call_timer(enabled),
        "ClearURLs" if interactive => {
            window.set_strip_tracking(enabled);
            window.invoke_preferences_changed();
        }
        _ => {}
    }
}

/// Fills the page's rows from the switches kept.
pub(super) fn show(window: &YapfastWindow, kept: &BTreeMap<String, bool>) {
    let global = window.global::<Plugins>();
    let row = |entry: &Entry, on: bool, note: &str| PluginRow {
        id: entry.id.into(),
        name: entry.id.into(),
        description: entry.description.into(),
        on,
        note: note.into(),
    };
    let toggles: Vec<PluginRow> = PORTED
        .iter()
        .filter(|entry| matches!(entry.port, Port::Toggle))
        .map(|entry| {
            let enabled = if entry.id == "ClearURLs" {
                window.get_strip_tracking()
            } else {
                on(kept, entry.id)
            };
            row(entry, enabled, "")
        })
        .collect();
    let built_in: Vec<PluginRow> = PORTED
        .iter()
        .filter_map(|entry| match entry.port {
            Port::BuiltIn(note) => Some(row(entry, true, note)),
            Port::Toggle => None,
        })
        .collect();
    global.set_toggles(ModelRc::new(VecModel::from(toggles)));
    global.set_built_in(ModelRc::new(VecModel::from(built_in)));
    global.set_missing(MISSING.join(", ").into());
}

/// Answers the page's switches, saving each flip.
pub(super) fn bind(
    window: &YapfastWindow,
    adapter: &std::rc::Rc<std::cell::RefCell<super::Adapter>>,
) {
    let adapter_handle = adapter;
    let adapter = adapter.clone();
    let weak = window.as_weak();
    window.global::<Plugins>().on_toggled(move |id, enabled| {
        let Some(window) = weak.upgrade() else { return };
        set(&window, &id, enabled, true);
        // ClearURLs is kept as the Messages page's switch, which saved it.
        let mut adapter = adapter.borrow_mut();
        if id != "ClearURLs" {
            adapter.layout.plugins.insert(id.to_string(), enabled);
            adapter.layout.write(&adapter.root);
        }
        show(&window, &adapter.layout.plugins);
        if id == "Themes" {
            load_themes(&mut adapter, &window, true);
        }
        // Without the boost, volumes kept above 200% come down to it.
        if id == "VolumeBooster" && !enabled {
            use yapfast_core::volume::{self, Kind};
            for (person, gain) in &adapter.layout.volumes {
                volume::set(Kind::Voice, person, *gain);
            }
            for (person, gain) in &adapter.layout.stream_volumes {
                volume::set(Kind::Stream, person, *gain);
            }
        }
    });
    let (state, weak) = (adapter_handle.clone(), window.as_weak());
    window
        .global::<Plugins>()
        .on_theme_toggled(move |file, enabled| {
            let Some(window) = weak.upgrade() else { return };
            let mut adapter = state.borrow_mut();
            if enabled {
                adapter.layout.css_themes.insert(file.to_string());
            } else {
                adapter.layout.css_themes.remove(file.as_str());
            }
            adapter.layout.write(&adapter.root);
            load_themes(&mut adapter, &window, true);
        });
    let (state, weak) = (adapter_handle.clone(), window.as_weak());
    window.global::<Plugins>().on_reload_themes(move || {
        let Some(window) = weak.upgrade() else { return };
        // Fetch imports and pictures again too, in case they changed.
        FETCHED.with_borrow_mut(HashMap::clear);
        PICTURES.with_borrow_mut(HashMap::clear);
        load_themes(&mut state.borrow_mut(), &window, true);
    });
    let state = adapter_handle.clone();
    window.global::<Plugins>().on_open_themes(move || {
        let folder = css_themes::folder(&state.borrow().root);
        if let Err(error) = std::fs::create_dir_all(&folder) {
            tracing::warn!(%error, "could not make the themes folder");
            return;
        }
        open_folder(&folder);
    });
    // Before the first frame, so the window starts in the themes' colours.
    if let Ok(mut adapter) = adapter_handle.try_borrow_mut() {
        load_themes(&mut adapter, window, false);
    }
}

thread_local! {
    /// The theme files last read, for their rows and what they port.
    static FILES: RefCell<Vec<css_themes::File>> = const { RefCell::new(Vec::new()) };
    /// What each `@import`ed URL held, or why it couldn't be fetched; kept
    /// until Reload so reading the folder again doesn't fetch it again.
    static FETCHED: RefCell<HashMap<String, Result<String, String>>> = RefCell::new(HashMap::new());
    /// The pictures themes show behind the window, by URL: `None` while
    /// one is on its way, or why it couldn't be shown.
    static PICTURES: RefCell<HashMap<String, Option<Result<slint::Image, String>>>> = RefCell::new(HashMap::new());
    /// The fonts themes bring, by URL: whether each registered, once tried.
    static FACES: RefCell<HashMap<String, Option<bool>>> = RefCell::new(HashMap::new());
    /// Yapfast's own font, from before a theme changed it.
    static OWN_FONT: RefCell<Option<slint::SharedString>> = const { RefCell::new(None) };
}

/// The most a theme's import, picture or font may be.
const MOST_BYTES: usize = 25 << 20;

/// Reads the themes folder again, shows its themes and ports the switched-on
/// ones onto the window, fetching what they need from the web.
fn load_themes(adapter: &mut Adapter, window: &YapfastWindow, refresh: bool) {
    let files = if on(&adapter.layout.plugins, "Themes") {
        css_themes::read(&css_themes::folder(&adapter.root))
    } else {
        Vec::new()
    };
    FILES.with_borrow_mut(|kept| *kept = files);
    apply_themes(adapter, window, refresh);
}

/// A theme's CSS with what it imports, as far as it's fetched, before it;
/// the imports not fetched yet, and those that failed.
fn gathered(css: &str, depth: u8, missing: &mut Vec<String>, failed: &mut Vec<String>) -> String {
    let mut text = String::new();
    if depth < 4 {
        for url in css_themes::imports(css)
            .into_iter()
            .filter(|url| css_themes::is_remote(url))
        {
            match FETCHED.with_borrow(|fetched| fetched.get(&url).cloned()) {
                Some(Ok(imported)) => {
                    text.push_str(&gathered(&imported, depth + 1, missing, failed));
                    text.push('\n');
                }
                Some(Err(error)) if error != PENDING => failed.push(format!("{url}: {error}")),
                Some(Err(_)) => {}
                None => missing.push(url),
            }
        }
    }
    text.push_str(css);
    text
}

/// What FETCHED holds for an import on its way.
const PENDING: &str = "fetching";

/// Bytes from `url`: over HTTPS, from a `data:` URL, or from a file in the
/// themes folder.
async fn fetch(url: String, folder: std::path::PathBuf) -> Result<Vec<u8>, String> {
    if let Some(data) = url.strip_prefix("data:") {
        let (kind, payload) = data.split_once(',').ok_or("a data URL without data")?;
        return if kind.ends_with(";base64") {
            base64(payload).ok_or_else(|| "a data URL that isn't base64".into())
        } else {
            Ok(payload.as_bytes().to_vec())
        };
    }
    if !css_themes::is_remote(&url) {
        let path = folder.join(url.trim_start_matches("./"));
        // Only from inside the themes folder.
        if !path.starts_with(&folder) || url.contains("..") {
            return Err("only files in the themes folder".into());
        }
        return std::fs::read(&path).map_err(|error| error.to_string());
    }
    let response = crate::update::client()?
        .get(&url)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())?;
    let body = response.bytes().await.map_err(|error| error.to_string())?;
    if body.len() > MOST_BYTES {
        return Err("it's larger than 25 MiB".into());
    }
    Ok(body.to_vec())
}

/// Standard base64, ignoring whitespace; `None` for anything else.
fn base64(text: &str) -> Option<Vec<u8>> {
    let value = |byte: u8| -> Option<u32> {
        Some(match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let digits: Vec<u8> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'=')
        .collect();
    let mut out = Vec::with_capacity(digits.len() * 3 / 4);
    for chunk in digits.chunks(4) {
        let mut bits = 0u32;
        for (index, &byte) in chunk.iter().enumerate() {
            bits |= value(byte)? << (18 - 6 * index);
        }
        let bytes = bits.to_be_bytes();
        out.extend_from_slice(&bytes[1..chunk.len()]);
    }
    Some(out)
}

/// A picture's pixels, no larger than 2560 pixels on its longer side, to
/// keep its memory down.
fn decode_backdrop(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let picture = image::load_from_memory(bytes).map_err(|error| error.to_string())?;
    let picture = if picture.width().max(picture.height()) > 2560 {
        picture.resize(2560, 2560, image::imageops::FilterType::Triangle)
    } else {
        picture
    };
    let rgba = picture.to_rgba8();
    Ok((rgba.width(), rgba.height(), rgba.into_raw()))
}

/// Starts fetching what the themes on need and don't have yet: imports,
/// their picture and their fonts. Each, as it arrives, ports the themes again.
fn fetch_missing(
    adapter: &Adapter,
    imports: Vec<String>,
    backdrop: Option<String>,
    faces: Vec<(String, String)>,
) {
    let folder = css_themes::folder(&adapter.root);
    for url in imports {
        if FETCHED.with_borrow(|fetched| fetched.contains_key(&url)) {
            continue;
        }
        FETCHED.with_borrow_mut(|fetched| fetched.insert(url.clone(), Err(PENDING.into())));
        let task = adapter.runtime.spawn(fetch(url.clone(), folder.clone()));
        arrived(adapter, async move {
            let result = task.await.unwrap_or_else(|_| Err("stopped partway".into()));
            let result = result.and_then(|bytes| {
                if bytes.len() > 2 << 20 {
                    Err("it's larger than 2 MiB".into())
                } else {
                    Ok(String::from_utf8_lossy(&bytes).into_owned())
                }
            });
            if let Err(error) = &result {
                tracing::warn!(%url, %error, "could not fetch a theme's import");
            }
            FETCHED.with_borrow_mut(|fetched| fetched.insert(url, result));
        });
    }
    if let Some(url) =
        backdrop.filter(|url| PICTURES.with_borrow(|pictures| !pictures.contains_key(url)))
    {
        PICTURES.with_borrow_mut(|pictures| pictures.insert(url.clone(), None));
        let fetching = adapter.runtime.spawn(fetch(url.clone(), folder.clone()));
        let runtime = adapter.runtime.clone();
        arrived(adapter, async move {
            let bytes = fetching
                .await
                .unwrap_or_else(|_| Err("stopped partway".into()));
            let decoded = match bytes {
                Ok(bytes) => runtime
                    .spawn_blocking(move || decode_backdrop(&bytes))
                    .await
                    .unwrap_or_else(|_| Err("stopped partway".into())),
                Err(error) => Err(error),
            };
            let shown = decoded.map(|(width, height, rgba)| {
                let pixels = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                    &rgba, width, height,
                );
                slint::Image::from_rgba8(pixels)
            });
            if let Err(error) = &shown {
                tracing::warn!(%url, %error, "could not show a theme's picture");
            }
            PICTURES.with_borrow_mut(|pictures| pictures.insert(url, Some(shown)));
        });
    }
    for (family, url) in faces {
        if FACES.with_borrow(|faces| faces.contains_key(&url)) {
            continue;
        }
        FACES.with_borrow_mut(|faces| faces.insert(url.clone(), None));
        let task = adapter.runtime.spawn(fetch(url.clone(), folder.clone()));
        arrived(adapter, async move {
            let registered = match task.await.unwrap_or_else(|_| Err("stopped partway".into())) {
                Ok(bytes) => crate::emoji_font::register_family(&family, bytes),
                Err(error) => {
                    tracing::warn!(%url, %error, "could not fetch a theme's font");
                    false
                }
            };
            FACES.with_borrow_mut(|faces| faces.insert(url, Some(registered)));
        });
    }
}

/// Runs `work` on the window's thread, then ports the themes again.
fn arrived(adapter: &Adapter, work: impl std::future::Future<Output = ()> + 'static) {
    let weak = adapter.weak.clone();
    let task = slint::spawn_local(async move {
        work.await;
        let Some(adapter) = weak.upgrade() else {
            return;
        };
        let window = adapter.borrow().window.upgrade();
        if let Some(window) = window {
            apply_themes(&mut adapter.borrow_mut(), &window, true);
        }
    });
    if let Err(error) = task {
        tracing::warn!(%error, "could not fetch what a theme needs");
    }
}

/// Shows the theme rows and ports the switched-on themes onto the window:
/// their colours over the theme shown, their picture behind it, their font.
fn apply_themes(adapter: &mut Adapter, window: &YapfastWindow, refresh: bool) {
    let global = window.global::<Plugins>();
    let dark = window.global::<yapfast_ui::Theme>().get_dark();
    let mut css: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let rows: Vec<PluginRow> = FILES.with_borrow(|files| {
        files
            .iter()
            .map(|file| {
                let on = adapter.layout.css_themes.contains(&file.file);
                let mut problems: Vec<String> = file.problem.iter().cloned().collect();
                let mut waiting = Vec::new();
                let text = gathered(&file.css, 0, &mut waiting, &mut problems);
                let note = if !on {
                    String::new()
                } else if !problems.is_empty() {
                    problems.join("; ")
                } else {
                    report(&css_themes::port(&[&text], dark), !waiting.is_empty())
                };
                if on {
                    missing.extend(waiting);
                    css.push(text);
                }
                PluginRow {
                    id: file.file.as_str().into(),
                    name: file.name.as_str().into(),
                    description: file.description.as_str().into(),
                    on,
                    note: note.into(),
                }
            })
            .collect()
    });
    let css: Vec<&str> = css.iter().map(String::as_str).collect();
    let port = css_themes::port(&css, dark);
    // The picture, once it's here.
    let picture = port.backdrop.as_ref().and_then(|url| {
        PICTURES.with_borrow(|pictures| pictures.get(url).cloned().flatten().and_then(Result::ok))
    });
    global.set_backdrop_shown(picture.is_some());
    global.set_backdrop(picture.clone().unwrap_or_default());
    global.set_backdrop_shade(port.shade.unwrap_or(slint::Color::from_argb_u8(0, 0, 0, 0)));
    // The font, once it's registered or if it's installed.
    let style = window.global::<yapfast_ui::ClientStyle>();
    let own =
        OWN_FONT.with_borrow_mut(|own| own.get_or_insert_with(|| style.get_native_font()).clone());
    let font = port
        .font
        .as_ref()
        .filter(|family| crate::emoji_font::has_family(family))
        .map_or(own, |family| family.as_str().into());
    if style.get_native_font() != font {
        style.set_native_font(font);
    }
    theme::set_overlay(&port.colours, picture.is_some());
    fetch_missing(adapter, missing, port.backdrop.clone(), port.faces.clone());
    global.set_themes_on(on(&adapter.layout.plugins, "Themes"));
    global.set_themes(ModelRc::new(VecModel::from(rows)));
    global.set_themes_folder(
        css_themes::folder(&adapter.root)
            .display()
            .to_string()
            .into(),
    );
    // The theme shown, again, with the overlay as it is now.
    let custom = &adapter.layout.custom_themes;
    let shown = theme::lookup(&window.get_theme_id(), custom)
        .or_else(|| theme::lookup("yap", custom))
        .map(|(_, shown)| shown);
    // Before the first frame, the window refreshes on its own.
    if let Some(shown) = shown
        && shown.apply(window)
    {
        adapter.restyle_mentions();
        if refresh {
            adapter.refresh(window);
        }
    }
}

/// What a theme's row says it ported, and what it couldn't.
fn report(port: &css_themes::Port, waiting: bool) -> String {
    let mut parts = Vec::new();
    match port.colours.len() {
        0 => {}
        1 => parts.push("1 colour".to_owned()),
        count => parts.push(format!("{count} colours")),
    }
    if let Some(url) = &port.backdrop {
        parts.push(
            match PICTURES.with_borrow(|pictures| pictures.get(url).cloned()) {
                Some(Some(Ok(_))) => "background picture".into(),
                Some(Some(Err(error))) => format!("background picture failed ({error})"),
                _ => "loading its background".into(),
            },
        );
    }
    if let Some(font) = &port.font {
        let brought = port
            .faces
            .iter()
            .any(|(family, _)| family.eq_ignore_ascii_case(font));
        parts.push(if crate::emoji_font::has_family(font) {
            format!("font {font}")
        } else if brought {
            format!("loading font {font}")
        } else {
            format!("font {font} isn't installed")
        });
    }
    if waiting {
        parts.push("fetching imports".into());
    }
    if parts.is_empty() {
        parts.push("nothing Yapfast can use".into());
    }
    if port.skipped > 0 {
        parts.push(format!(
            "{} rules for Discord's own layout skipped",
            port.skipped
        ));
    }
    parts.join(" · ")
}

/// Opens `folder` in the file manager.
fn open_folder(folder: &std::path::Path) {
    #[cfg(windows)]
    let opened = std::process::Command::new("explorer")
        .arg(folder)
        .spawn()
        .map(drop);
    #[cfg(not(windows))]
    let opened = std::process::Command::new("xdg-open")
        .arg(folder)
        .env_remove("LD_LIBRARY_PATH")
        .spawn()
        .map(drop);
    if let Err(error) = opened {
        tracing::warn!(%error, "could not open the themes folder");
    }
}
