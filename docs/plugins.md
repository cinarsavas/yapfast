# Plugins

Settings → Plugins holds tweaks ported from Equicord's plugins, by their
Equicord names. Each with a switch is on unless turned off, and
`layout.json` keeps the choice under `plugins`, by name. `src/ui/plugins.rs`
lists them, and sets each switch where it acts: in
`yapfast-core/src/plugins.rs` for those the core reads, or on the `Plugins`
global in `ui/yapfast/plugins.slint` for those the interface reads.

- **MessageLogger**: a Discord message deleted while its channel is loaded
  stays, greyed, with `(deleted)` under it, and an edit keeps the earlier
  text above the message as subtext (`change` in
  `discord_text/open_channel.rs`). Only for this run of Yapfast; your own
  deletions and apps' ephemeral answers still go.
- **VolumeBooster**: people's and streams' sliders reach 400%, a gain of 8
  (`volume::BOOSTED_MAX`). Turning it off brings louder volumes back to 200%.
- **FixImagesQuality**: the image viewer opens PNG and JPEG files from their
  original URL; GIFs, WebPs and embeds keep Discord's scaled copy.
- **BlurNSFW**: pictures and videos in an age-restricted channel, or a
  thread in one, show as spoilers.
- **FullVCPFP**: a call tile without a camera shows the profile picture as a
  square the tile's height, on a dimmed copy of itself filling the tile.
- **CallTimer**: shows or hides the call's time in the voice dock.
- **ClearURLs**: the Messages page's "Remove tracking from links" switch.
- **Themes**: Discord CSS themes, as Equicord, Vencord and BetterDiscord
  load them, from `themes` in Yapfast's data folder
  (`%LOCALAPPDATA%\Yapfast\Yapfast\data\themes` on Windows), each with a
  switch of its own; `layout.json` keeps those on in `css_themes`, by file
  name. Turning one on ports it onto Yapfast; see below.

## Themes

Turning a theme on ports it: Yapfast has no web page for its CSS to style,
so `src/ui/css_themes.rs` reads the theme for what Yapfast can draw and
`src/ui/plugins.rs` reshapes the window with it. Each theme's row reports
what came across and how many rules it skipped.

- **Colours.** The custom properties a theme declares (leaving out those
  in a `.theme-light` rule on a dark theme, and the other way round), with
  `var()` references and their fallbacks followed, in `#hex`, `rgb()`,
  `hsl()` and their alpha forms. Discord's variables map onto `Theme`'s
  colours, the newer names (`--background-base-lower`, `--text-default`)
  before the older (`--background-primary`, `--text-normal`); a variable
  named after a colour in `ui/theme.slint`, as `--yapfast-accent`, sets it
  directly. They go over the theme chosen in Appearance
  (`theme::set_overlay`), the last theme switched on winning.
- **Background picture.** A `url()` in a variable whose name says
  background, bg, wallpaper or backdrop (`--background-image` first), or in
  a `background` on `body`, `html`, `:root` or Discord's app mount. It's
  fetched (HTTPS, a `data:` URL, or a file in the themes folder, up to
  25 MiB), scaled to at most 2560 pixels and drawn behind the whole window,
  darkened by `--background-shading` if the theme sets it, under the chat's
  colour. See-through colours then stay see-through, so the picture shows
  through the panels a theme makes translucent; without a picture they mix
  with the colour they replace.
- **Font.** `--font-primary` and its like, or a `font-family` on the whole
  page. Fonts the theme brings in `@font-face` rules, its own or from an
  imported Google Fonts sheet, are fetched and registered if they're
  TrueType or OpenType (`emoji_font::register_family`); WOFF2 isn't read. A
  family that's neither brought nor installed leaves Yapfast's own font.
- **Imports.** `@import`s of files beside the theme are read with it, and
  of files on the web fetched over HTTPS once, up to 2 MiB, four deep,
  until Reload.

Rules that style Discord's own elements by class name (spacing, hiding,
moving or resizing them) don't port: Yapfast's interface isn't those
elements.
