//! Discord CSS themes, as Equicord's and BetterDiscord's `.css` files are:
//! the Themes plugin reads the colours a theme gives Discord's CSS
//! variables and lays them over Yapfast's own theme. Yapfast draws with
//! Slint, not CSS, so a theme's selectors, backgrounds and fonts don't
//! apply; its colours do. A variable named `--yapfast-<colour>`, after a
//! colour in `ui/theme.slint`, sets that colour directly.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use slint::Color;

use super::theme::{self, Theme};

/// A theme file in the themes folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct File {
    /// Its file name, which `layout.json` keeps it on by.
    pub file: String,
    /// The `@name` its header gives, or the file's name.
    pub name: String,
    /// The `@description` its header gives.
    pub description: String,
    /// Its text, with any `@import`ed files' text before it.
    pub css: String,
    /// What went wrong reading it or what it imports.
    pub problem: Option<String>,
}

/// Discord's variables, and the colour of Yapfast's each sets: the first a
/// theme gives wins. Newer names (2024 on) come before older ones.
const DISCORD: &[(&str, &[&str])] = &[
    (
        "rail",
        &["--background-base-lowest", "--background-tertiary"],
    ),
    (
        "sidebar",
        &["--background-base-lowest", "--background-secondary"],
    ),
    (
        "panel",
        &["--background-base-low", "--background-secondary-alt"],
    ),
    ("chat", &["--background-base-lower", "--background-primary"]),
    (
        "stage",
        &["--background-base-lower", "--background-primary"],
    ),
    (
        "raised",
        &["--background-surface-high", "--background-floating"],
    ),
    (
        "tooltip",
        &["--background-surface-high", "--background-floating"],
    ),
    (
        "field",
        &[
            "--background-base-low",
            "--channeltextarea-background",
            "--input-background",
        ],
    ),
    (
        "sunken",
        &["--background-base-lowest", "--background-tertiary"],
    ),
    (
        "hover",
        &[
            "--interactive-background-hover",
            "--background-modifier-hover",
        ],
    ),
    (
        "row-hover",
        &["--background-message-hover", "--background-modifier-hover"],
    ),
    (
        "active",
        &[
            "--interactive-background-selected",
            "--background-modifier-selected",
        ],
    ),
    ("line", &["--border-subtle", "--background-modifier-accent"]),
    (
        "outline",
        &["--border-subtle", "--background-modifier-accent"],
    ),
    (
        "outline-chat",
        &["--border-subtle", "--background-modifier-accent"],
    ),
    (
        "outline-field",
        &["--border-subtle", "--background-modifier-accent"],
    ),
    ("text", &["--text-default", "--text-normal"]),
    (
        "secondary",
        &[
            "--text-secondary",
            "--header-secondary",
            "--interactive-normal",
        ],
    ),
    ("muted", &["--text-muted"]),
    ("faint", &["--interactive-muted", "--text-muted"]),
    (
        "accent",
        &[
            "--control-primary-background-default",
            "--brand-experiment",
            "--brand-500",
            "--button-filled-brand-background",
        ],
    ),
    (
        "accent-hover",
        &[
            "--control-primary-background-hover",
            "--brand-experiment-560",
            "--brand-560",
            "--button-filled-brand-background-hover",
        ],
    ),
    (
        "danger",
        &[
            "--control-critical-primary-background-default",
            "--status-danger",
            "--button-danger-background",
        ],
    ),
    ("live", &["--status-positive", "--green-360"]),
    ("link", &["--text-link"]),
    (
        "button-default",
        &[
            "--control-secondary-background-default",
            "--button-secondary-background",
        ],
    ),
    (
        "button-default-hover",
        &[
            "--control-secondary-background-hover",
            "--button-secondary-background-hover",
        ],
    ),
];

/// The themes folder: `themes` in Yapfast's data folder.
pub fn folder(root: &Path) -> PathBuf {
    root.join("themes")
}

/// Reads every `.css` file in `folder`, by name. Their `@import`s of other
/// files stay to [`imports`]; local ones are read here.
pub fn read(folder: &Path) -> Vec<File> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<File> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("css"))
        })
        .filter_map(|path| {
            let file = path.file_name()?.to_string_lossy().into_owned();
            Some(match std::fs::read_to_string(&path) {
                Ok(css) => from_text(file, css, folder),
                Err(error) => File {
                    name: file.clone(),
                    file,
                    problem: Some(error.to_string()),
                    ..File::default()
                },
            })
        })
        .collect();
    files.sort_by_key(|file| file.name.to_lowercase());
    files
}

/// A theme from its text, with the files it imports from `folder` read in.
fn from_text(file: String, css: String, folder: &Path) -> File {
    let meta = |key: &str| {
        css.lines()
            .take(40)
            .find_map(|line| {
                let line = line.trim().trim_start_matches(['*', '/']).trim();
                line.strip_prefix(key)
                    .filter(|rest| rest.starts_with(char::is_whitespace))
                    .map(|rest| rest.trim().to_owned())
            })
            .unwrap_or_default()
    };
    let name = Some(meta("@name"))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| {
            file.trim_end_matches(".css")
                .trim_end_matches(".theme")
                .to_owned()
        });
    let description = meta("@description");
    let mut text = String::new();
    for import in imports(&css) {
        if !is_remote(&import) {
            // A local import, from beside the theme.
            if let Ok(imported) = std::fs::read_to_string(folder.join(&import)) {
                text.push_str(&imported);
                text.push('\n');
            }
        }
    }
    text.push_str(&css);
    File {
        file,
        name,
        description,
        css: text,
        problem: None,
    }
}

/// Whether an import is fetched over the network.
pub fn is_remote(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// The files `css` imports, as `@import url("…")` or `@import "…"`.
pub fn imports(css: &str) -> Vec<String> {
    let css = without_comments(css);
    let mut found = Vec::new();
    let mut rest = css.as_str();
    while let Some(at) = rest.find("@import") {
        rest = &rest[at + "@import".len()..];
        let statement = rest.split(';').next().unwrap_or_default().trim();
        let inner = statement
            .strip_prefix("url(")
            .and_then(|inner| inner.split(')').next())
            .unwrap_or(statement);
        let url = inner.trim().trim_matches(['"', '\'']).trim();
        if !url.is_empty() {
            found.push(url.to_owned());
        }
    }
    found
}

fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// One declaration in a theme: the selectors of the rules around it,
/// innermost last, its property and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    pub selectors: Vec<String>,
    pub property: String,
    pub value: String,
}

/// Every declaration in `css`, in order, with the rules around it; `@import`
/// statements and comments left out.
pub fn declarations(css: &str) -> Vec<Declaration> {
    let css = without_comments(css);
    let mut found = Vec::new();
    let mut selectors: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0usize;
    for character in css.chars() {
        if let Some(open) = quote {
            current.push(character);
            if character == open {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' => {
                quote = Some(character);
                current.push(character);
            }
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(character);
            }
            '{' if depth == 0 => {
                selectors.push(std::mem::take(&mut current).trim().to_owned());
            }
            ';' | '}' if depth == 0 => {
                if let Some((property, value)) = declaration(&current) {
                    found.push(Declaration {
                        selectors: selectors.clone(),
                        property,
                        value,
                    });
                }
                current.clear();
                if character == '}' {
                    selectors.pop();
                }
            }
            _ => current.push(character),
        }
    }
    found
}

/// Whether a rule is for another of Discord's themes than the one shown:
/// for a dark window, those first naming `.theme-light`, or Onyx's
/// `.theme-midnight`; for a light one, those first naming a dark theme.
/// The first theme a selector names is the one it's for, as in
/// `:is(.theme-dark, .theme-light .theme-dark)`.
fn other_theme(selectors: &[String], dark: bool) -> bool {
    selectors.iter().any(|selector| {
        let first = [
            "theme-light",
            "theme-darker",
            "theme-dark",
            "theme-midnight",
        ]
        .iter()
        .filter_map(|name| Some((selector.find(name)?, *name)))
        .min_by_key(|(at, name)| (*at, std::cmp::Reverse(name.len())))
        .map(|(_, name)| name);
        match first {
            None => false,
            Some(name) if dark => matches!(name, "theme-light" | "theme-midnight"),
            Some(name) => name != "theme-light",
        }
    })
}

/// Every custom property `css` declares, by name, the last declaration of
/// each winning. Those in a rule for another theme than the one shown are
/// left out; see [`other_theme`].
pub fn variables(css: &str, dark: bool) -> HashMap<String, String> {
    declarations(css)
        .into_iter()
        .filter(|found| found.property.starts_with("--"))
        .filter(|found| !other_theme(&found.selectors, dark))
        .map(|found| (found.property, found.value))
        .collect()
}

/// `property: value`, without `!important`; `@import`s and other
/// at-statements aren't declarations.
fn declaration(text: &str) -> Option<(String, String)> {
    let text = text.trim();
    if text.starts_with('@') {
        return None;
    }
    let (name, value) = text.split_once(':')?;
    let name = name.trim();
    if name.is_empty() || name.contains(char::is_whitespace) {
        return None;
    }
    let value = value.trim().trim_end_matches("!important").trim();
    // Custom properties keep their case, as CSS matches them by it.
    let name = if name.starts_with("--") {
        name.to_owned()
    } else {
        name.to_ascii_lowercase()
    };
    Some((name, value.to_owned()))
}

/// `value` with each `var(--name, fallback)` replaced by what it stands
/// for, so far as `variables` says.
fn resolve(value: &str, variables: &HashMap<String, String>, depth: u8) -> Option<String> {
    if depth > 16 {
        return None;
    }
    let Some(start) = value.find("var(") else {
        return Some(value.to_owned());
    };
    // The matching parenthesis.
    let inner_start = start + 4;
    let mut level = 1;
    let mut end = None;
    for (offset, character) in value[inner_start..].char_indices() {
        match character {
            '(' => level += 1,
            ')' => {
                level -= 1;
                if level == 0 {
                    end = Some(inner_start + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end?;
    let inner = &value[inner_start..end];
    let (name, fallback) = match inner.split_once(',') {
        Some((name, fallback)) => (name.trim(), Some(fallback.trim())),
        None => (inner.trim(), None),
    };
    let replacement = match variables.get(name) {
        Some(found) => resolve(found, variables, depth + 1),
        None => None,
    }
    .or_else(|| fallback.and_then(|fallback| resolve(fallback, variables, depth + 1)))?;
    let joined = format!("{}{}{}", &value[..start], replacement, &value[end + 1..]);
    resolve(&joined, variables, depth + 1)
}

/// A CSS colour: `#hex`, `rgb()`, `rgba()`, `hsl()`, `hsla()`, with commas
/// or spaces and a `/ alpha`, or `white`, `black` or `transparent`.
pub fn colour(text: &str) -> Option<Color> {
    let text = text.trim();
    match text.to_ascii_lowercase().as_str() {
        "white" => return Some(Color::from_rgb_u8(255, 255, 255)),
        "black" => return Some(Color::from_rgb_u8(0, 0, 0)),
        "transparent" => return Some(Color::from_argb_u8(0, 0, 0, 0)),
        _ => {}
    }
    if let Some(digits) = text.strip_prefix('#') {
        // #rgba, which Slint's own parser doesn't take.
        if digits.len() == 4 {
            let expanded: String = digits.chars().flat_map(|digit| [digit, digit]).collect();
            return theme::parse(&format!("#{expanded}"));
        }
        return theme::parse(text);
    }
    let (function, rest) = text.split_once('(')?;
    let arguments = rest.strip_suffix(')')?;
    let (channels, alpha) = match arguments.split_once('/') {
        Some((channels, alpha)) => (channels, Some(alpha)),
        None => (arguments, None),
    };
    let mut parts: Vec<&str> = channels
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect();
    let alpha = match alpha {
        Some(alpha) => Some(alpha.trim()),
        None if parts.len() == 4 => parts.pop(),
        None => None,
    };
    if parts.len() != 3 {
        return None;
    }
    let number = |part: &str, scale: f32| -> Option<f32> {
        match part.strip_suffix('%') {
            Some(percent) => percent
                .parse::<f32>()
                .ok()
                .map(|value| value / 100.0 * scale),
            None => part.parse::<f32>().ok(),
        }
    };
    let alpha = match alpha {
        Some(alpha) => number(alpha, 1.0)?.clamp(0.0, 1.0),
        None => 1.0,
    };
    let byte = |value: f32| value.round().clamp(0.0, 255.0) as u8;
    let (red, green, blue) = match function.trim().to_ascii_lowercase().as_str() {
        "rgb" | "rgba" => (
            number(parts[0], 255.0)?,
            number(parts[1], 255.0)?,
            number(parts[2], 255.0)?,
        ),
        "hsl" | "hsla" => {
            let hue = parts[0].trim_end_matches("deg").parse::<f32>().ok()?;
            let saturation = number(parts[1], 1.0)?;
            let lightness = number(parts[2], 1.0)?;
            // A bare number for saturation or lightness is out of 100.
            let unit = |value: f32, part: &str| {
                if part.ends_with('%') {
                    value
                } else {
                    value / 100.0
                }
            };
            let (red, green, blue) =
                hsl(hue, unit(saturation, parts[1]), unit(lightness, parts[2]));
            (red * 255.0, green * 255.0, blue * 255.0)
        }
        _ => return None,
    };
    Some(Color::from_argb_u8(
        byte(alpha * 255.0),
        byte(red),
        byte(green),
        byte(blue),
    ))
}

fn hsl(hue: f32, saturation: f32, lightness: f32) -> (f32, f32, f32) {
    let saturation = saturation.clamp(0.0, 1.0);
    let lightness = lightness.clamp(0.0, 1.0);
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let hue = hue.rem_euclid(360.0) / 60.0;
    let x = chroma * (1.0 - (hue % 2.0 - 1.0).abs());
    let (red, green, blue) = match hue as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let lift = lightness - chroma / 2.0;
    (red + lift, green + lift, blue + lift)
}

/// The colours the themes' CSS sets, by Yapfast colour name, the later
/// theme winning where two set one.
pub fn overrides(css: &[&str], dark: bool) -> Vec<(String, Color)> {
    let mut variables = HashMap::new();
    for text in css {
        variables.extend(self::variables(text, dark));
    }
    let lookup = |name: &str| {
        variables
            .get(name)
            .and_then(|value| resolve(value, &variables, 0))
            .and_then(|value| colour(&value))
    };
    let mut found: Vec<(String, Color)> = Vec::new();
    for name in Theme::NAMES {
        let token = name.replace('_', "-");
        let direct = lookup(&format!("--yapfast-{token}"));
        let mapped = || {
            DISCORD
                .iter()
                .find(|(colour, _)| *colour == token)
                .and_then(|(_, names)| names.iter().find_map(|name| lookup(name)))
        };
        if let Some(colour) = direct.or_else(mapped) {
            found.push((token, colour));
        }
    }
    // A soft accent follows the accent unless the theme sets one.
    if !found.iter().any(|(name, _)| name == "accent-soft")
        && let Some(&(_, accent)) = found.iter().find(|(name, _)| name == "accent")
    {
        found.push(("accent-soft".into(), accent.with_alpha(0.15)));
    }
    found
}

/// What a theme's CSS becomes in Yapfast: what the port tool takes from
/// it to reshape the window, and how much of it it couldn't.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Port {
    /// Colours, by Yapfast colour name; see [`overrides`].
    pub colours: Vec<(String, Color)>,
    /// The picture the window shows behind its panels: an `https://` URL, a
    /// `data:` URL or a file beside the theme.
    pub backdrop: Option<String>,
    /// What to lay over the picture to darken or tint it, from a shading
    /// variable: a colour, or a percentage or fraction of black.
    pub shade: Option<Color>,
    /// The font family the theme sets for text.
    pub font: Option<String>,
    /// The fonts the theme brings, by family, each from a URL or file.
    pub faces: Vec<(String, String)>,
    /// Declarations that style Discord's own elements, which Yapfast doesn't
    /// have, so they don't port.
    pub skipped: usize,
}

/// Families CSS names generically, which Yapfast's own font stands for.
const GENERIC_FONTS: &[&str] = &[
    "sans-serif",
    "serif",
    "monospace",
    "system-ui",
    "cursive",
    "fantasy",
    "inherit",
    "initial",
    "unset",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "-apple-system",
    "blinkmacsystemfont",
];

/// The first `url(…)` in `value`, unquoted.
fn first_url(value: &str) -> Option<String> {
    let start = value.find("url(")? + 4;
    let end = value[start..].find(')')? + start;
    let url = value[start..end].trim().trim_matches(['"', '\'']).trim();
    (!url.is_empty()).then(|| url.to_owned())
}

/// The first family in a `font-family` list that isn't a generic one; none
/// for a list that starts with Discord's own font, which Yapfast's stands
/// for.
fn first_font(value: &str) -> Option<String> {
    let first = value
        .split(',')
        .next()
        .unwrap_or_default()
        .trim()
        .trim_matches(['"', '\''])
        .to_ascii_lowercase();
    if ["gg sans", "whitney", "ggsans"].contains(&first.as_str()) {
        return None;
    }
    value
        .split(',')
        .map(|family| family.trim().trim_matches(['"', '\'']).trim())
        .find(|family| {
            !family.is_empty()
                && !family.starts_with("var(")
                && !GENERIC_FONTS.contains(&family.to_ascii_lowercase().as_str())
        })
        .map(str::to_owned)
}

/// Whether a rule's selectors style the whole window, as themes style
/// Discord's page.
fn whole_window(selectors: &[String]) -> bool {
    selectors.iter().any(|selector| {
        let selector = selector.to_ascii_lowercase();
        [
            "body",
            "html",
            ":root",
            "#app-mount",
            ".app-mount",
            "appmount",
            ".bg_",
            ".bg-",
            "[class*=bg]",
            ".app_",
            "[class^=app]",
            ".layers",
        ]
        .iter()
        .any(|part| selector.contains(part))
    })
}

/// Ports themes: their colours, the picture behind the window, its shading,
/// their font and the fonts they bring. A later theme wins where two set
/// the same thing.
pub fn port(css: &[&str], dark: bool) -> Port {
    let mut variables = HashMap::new();
    for text in css {
        variables.extend(self::variables(text, dark));
    }
    let resolved = |value: &str| resolve(value, &variables, 0);
    let mut port = Port {
        colours: overrides(css, dark),
        ..Port::default()
    };
    // Variables themes commonly use for the picture, its shading and font.
    let named = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| variables.get(*name).and_then(|value| resolved(value)))
    };
    port.backdrop = variables
        .iter()
        .filter(|(name, _)| {
            let name = name.to_ascii_lowercase();
            ["background", "bg", "wallpaper", "backdrop"]
                .iter()
                .any(|word| name.contains(word))
        })
        .filter_map(|(name, value)| Some((name.clone(), first_url(&resolved(value)?)?)))
        // The same choice each time, whichever order the map holds them in.
        .min_by_key(|(name, _)| (!name.contains("image"), name.clone()))
        .map(|(_, url)| url);
    if let Some(shade) = named(&[
        "--background-shading",
        "--background-dim",
        "--bg-dim",
        "--background-darken",
    ]) {
        let amount = shade
            .trim()
            .strip_suffix('%')
            .and_then(|percent| percent.parse::<f32>().ok().map(|value| value / 100.0))
            .or_else(|| shade.trim().parse::<f32>().ok());
        port.shade = colour(&shade).or_else(|| {
            amount.map(|amount| Color::from_rgb_u8(0, 0, 0).with_alpha(amount.clamp(0.0, 0.95)))
        });
    }
    port.font = named(&[
        "--font-primary",
        "--main-font",
        "--font",
        "--font-family",
        "--font-display",
    ])
    .and_then(|value| first_font(&value));
    for text in css {
        for found in declarations(text) {
            if found.property.starts_with("--") || other_theme(&found.selectors, dark) {
                continue;
            }
            let face = found
                .selectors
                .last()
                .is_some_and(|selector| selector.eq_ignore_ascii_case("@font-face"));
            if face {
                continue;
            }
            let value = resolved(&found.value).unwrap_or_default();
            match found.property.as_str() {
                "background" | "background-image" if whole_window(&found.selectors) => {
                    if let Some(url) = first_url(&value) {
                        port.backdrop = Some(url);
                        continue;
                    }
                }
                "font-family"
                    if whole_window(&found.selectors)
                        || found
                            .selectors
                            .iter()
                            .any(|selector| selector.trim() == "*") =>
                {
                    if let Some(family) = first_font(&value) {
                        port.font = Some(family);
                        continue;
                    }
                }
                _ => {}
            }
            port.skipped += 1;
        }
        port.faces.extend(faces(text));
    }
    port
}

/// The fonts `@font-face` rules in `css` bring: each family and the first
/// file it names that Yapfast can read (TrueType or OpenType).
pub fn faces(css: &str) -> Vec<(String, String)> {
    let mut rules: Vec<(String, Option<String>, Vec<String>)> = Vec::new();
    for found in declarations(css) {
        let Some(selector) = found.selectors.last() else {
            continue;
        };
        if !selector.eq_ignore_ascii_case("@font-face") {
            continue;
        }
        // A new rule starts where the last one already has this property.
        let fresh = match rules.last() {
            None => true,
            Some((_, family, sources)) => match found.property.as_str() {
                "font-family" => family.is_some(),
                "src" => !sources.is_empty(),
                _ => false,
            },
        };
        if fresh {
            rules.push((selector.clone(), None, Vec::new()));
        }
        let rule = rules.last_mut().expect("just pushed");
        match found.property.as_str() {
            "font-family" => {
                rule.1 = first_font(&found.value)
                    .or_else(|| Some(found.value.trim_matches(['"', '\'']).to_owned()))
            }
            "src" => rule.2 = found.value.split(',').filter_map(first_url).collect(),
            _ => {}
        }
    }
    rules
        .into_iter()
        .filter_map(|(_, family, sources)| {
            let source = sources.into_iter().find(|url| {
                let path = url
                    .split(['?', '#'])
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                path.ends_with(".ttf")
                    || path.ends_with(".otf")
                    || url.starts_with("data:font/ttf")
                    || url.starts_with("data:font/otf")
            })?;
            Some((family?, source))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_colours_in_each_form() {
        let opaque = |red, green, blue| Some(Color::from_rgb_u8(red, green, blue));
        assert_eq!(colour("#fff"), opaque(255, 255, 255));
        assert_eq!(colour("#112233"), opaque(0x11, 0x22, 0x33));
        assert_eq!(colour("rgb(1, 2, 3)"), opaque(1, 2, 3));
        assert_eq!(colour("rgb(1 2 3)"), opaque(1, 2, 3));
        assert_eq!(
            colour("rgba(0,0,0,0.5)").map(|colour| colour.alpha()),
            Some(128)
        );
        assert_eq!(colour("hsl(0, 100%, 50%)"), opaque(255, 0, 0));
        assert_eq!(colour("hsl(240 100% 50% / 1)"), opaque(0, 0, 255));
        assert_eq!(colour("calc(1px)"), None);
    }

    #[test]
    fn maps_discord_variables_through_references() {
        let css = r#"
            /* @name Test */
            :root { --main: #102030; --hsl: 0 0% 100%; }
            .theme-dark { --background-primary: var(--main); --text-normal: hsl(var(--hsl) / 1); }
            .theme-light { --background-primary: #ffffff; }
            .theme-dark { --yapfast-accent: rgb(255 0 0); }
        "#;
        let found = overrides(&[css], true);
        let get = |name: &str| {
            found
                .iter()
                .find(|(token, _)| token == name)
                .map(|(_, colour)| *colour)
        };
        assert_eq!(get("chat"), Some(Color::from_rgb_u8(0x10, 0x20, 0x30)));
        assert_eq!(get("text"), Some(Color::from_rgb_u8(255, 255, 255)));
        assert_eq!(get("accent"), Some(Color::from_rgb_u8(255, 0, 0)));
        assert!(get("accent-soft").is_some());
        assert_eq!(get("link"), None);
    }

    #[test]
    fn ports_the_picture_font_and_faces() {
        let css = r#"
            :root { --background-image: url("https://example.org/bg.png"); --background-shading: 40%; --font-primary: "Inter", sans-serif; }
            @font-face { font-family: "Inter"; src: url(https://example.org/inter.woff2) format("woff2"), url(https://example.org/inter.ttf); }
            .sidebar_abc { padding: 4px; }
        "#;
        let port = port(&[css], true);
        assert_eq!(port.backdrop.as_deref(), Some("https://example.org/bg.png"));
        assert_eq!(port.shade.map(|shade| shade.alpha()), Some(102));
        assert_eq!(port.font.as_deref(), Some("Inter"));
        assert_eq!(
            port.faces,
            vec![(
                "Inter".to_owned(),
                "https://example.org/inter.ttf".to_owned()
            )]
        );
        assert_eq!(port.skipped, 1);
        let body = port_body();
        assert_eq!(body.backdrop.as_deref(), Some("wall.jpg"));
        assert_eq!(body.font.as_deref(), Some("Comic Neue"));
    }

    #[test]
    fn ports_clearvision_style_scopes() {
        let css = r#"
            :is(.theme-light,.theme-dark .theme-light) { --background-shading: rgba(252, 252, 252, 0.3); }
            :is(.theme-dark,.theme-light .theme-dark) { --background-shading: rgba(0, 0, 0, 0.4); }
            :is(.theme-midnight,.theme-light .theme-midnight) { --background-shading: rgba(0, 0, 0, 0.8); }
            :root { --main-font: 'gg sans', Whitney, Helvetica, sans-serif; --background-image: url(https://example.org/s.jpg); }
        "#;
        let port = port(&[css], true);
        assert_eq!(port.shade, Some(Color::from_argb_u8(102, 0, 0, 0)));
        assert_eq!(port.font, None);
        assert_eq!(port.backdrop.as_deref(), Some("https://example.org/s.jpg"));
        let light = super::port(&[css], false);
        assert_eq!(light.shade.map(|shade| shade.red()), Some(252));
    }

    fn port_body() -> Port {
        port(
            &[
                "body { background: #000 url('wall.jpg') center / cover; font-family: 'Comic Neue', cursive; }",
            ],
            true,
        )
    }

    #[test]
    fn finds_imports_and_header() {
        let css = "/**\n * @name Midnight\n * @description Dark and blue\n */\n@import url(\"https://example.org/a.css\");\n@import 'local.css';";
        assert_eq!(imports(css), vec!["https://example.org/a.css", "local.css"]);
        let file = from_text(
            "midnight.theme.css".into(),
            css.into(),
            Path::new("/nowhere"),
        );
        assert_eq!(file.name, "Midnight");
        assert_eq!(file.description, "Dark and blue");
    }
}
