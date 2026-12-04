//! Nota's visual system: bundled fonts and the Light and Dark palettes.
//!
//! Light is warm paper. Dark is its own palette, not an inversion.

use std::borrow::Cow;

use gpui_kit::component::label::Label;
use gpui_kit::component::{ActiveTheme as _, IconNamed, Theme, ThemeMode};
use gpui_kit::{
    App, AssetSource, Hsla, Rgba, SharedString, Styled as _, Window, px, relative, rgb,
};

/// Note Title, Write body, and Preview prose.
pub const READING_FONT: &str = "Gelasio";
/// Controls. Preview, including its headings, uses `READING_FONT`.
pub const CONTROL_FONT: &str = "Source Sans 3";
/// Code and the Split editor.
pub const CODE_FONT: &str = "Source Code Pro";

/// Routine status text, such as the Save Status, the word count, and Backup
/// Health: the font, size, and line height of a button label, in the muted color.
pub fn status_label(text: impl Into<SharedString>, cx: &App) -> Label {
    Label::new(text)
        .font_family(CONTROL_FONT)
        .text_sm()
        .line_height(relative(1.25))
        .text_color(cx.theme().muted_foreground)
}

/// Registers the bundled TrueType fonts. Call once, before the first window opens.
pub fn register_fonts(cx: &App) -> gpui_kit::Result<()> {
    macro_rules! font {
        ($file:literal) => {
            Cow::Borrowed(include_bytes!(concat!("../../../assets/fonts/", $file)).as_slice())
        };
    }
    cx.text_system().add_fonts(vec![
        font!("Gelasio-Regular.ttf"),
        font!("Gelasio-Italic.ttf"),
        font!("Gelasio-Bold.ttf"),
        font!("Gelasio-BoldItalic.ttf"),
        font!("SourceSans3-Regular.ttf"),
        font!("SourceSans3-Semibold.ttf"),
        font!("SourceCodePro-Regular.ttf"),
    ])
}

struct Palette {
    surface: u32,
    sidebar: u32,
    ink: u32,
    muted: u32,
    border: u32,
    border_strong: u32,
    /// Selection, hover, and active View Mode controls.
    selected: u32,
    /// Focus rings.
    signal: u32,
    /// Tags and links.
    link: u32,
    danger: u32,
    success: u32,
}

const LIGHT: Palette = Palette {
    surface: 0xFDFCF9,
    sidebar: 0xF0EDE6,
    ink: 0x332F2A,
    muted: 0x6E685F,
    border: 0xE6E2DA,
    border_strong: 0xD8D1C5,
    selected: 0xF2E0BE,
    signal: 0xE7A858,
    link: 0x79501D,
    danger: 0xC0392B,
    success: 0x245E4B,
};

const DARK: Palette = Palette {
    surface: 0x25221F,
    sidebar: 0x211F1C,
    ink: 0xF7F5F1,
    muted: 0xB9B0A4,
    border: 0x3A3733,
    border_strong: 0x51493E,
    selected: 0x3A3022,
    signal: 0xE7A858,
    link: 0xE7B970,
    danger: 0xF97066,
    success: 0xA8CDBE,
};

/// Warm Capture Yellow, for primary actions in both themes.
const CAPTURE: u32 = 0xFFB340;
const CAPTURE_INK: u32 = 0x332F2A;

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn translucent(hex: u32, alpha: f32) -> Hsla {
    Rgba {
        a: alpha,
        ..rgb(hex)
    }
    .into()
}

/// Switches the window to `mode` and replaces the kit's colors and fonts with Nota's.
pub fn apply(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    Theme::change(mode, Some(window), cx);
    let palette = if mode.is_dark() { &DARK } else { &LIGHT };
    // `Theme::update` keeps the kit's derived tokens in step with these colors.
    Theme::update(cx, |theme| paint(theme, palette));
}

fn paint(theme: &mut Theme, palette: &Palette) {
    theme.font_family = CONTROL_FONT.into();
    theme.mono_font_family = CODE_FONT.into();
    theme.font_size = px(14.);

    let colors = &mut theme.colors;
    colors.background = color(palette.surface);
    colors.foreground = color(palette.ink);
    colors.caret = color(palette.ink);
    colors.muted = color(palette.sidebar);
    colors.muted_foreground = color(palette.muted);
    colors.border = color(palette.border);
    colors.input = color(palette.border_strong);
    colors.ring = color(palette.signal);
    colors.selection = color(palette.selected);
    colors.overlay = translucent(palette.surface, 0.8);
    colors.link = color(palette.link);
    colors.link_hover = color(palette.link);
    colors.link_active = color(palette.link);

    colors.accent = color(palette.selected);
    colors.accent_foreground = color(palette.ink);
    colors.list_active = color(palette.selected);
    colors.list_hover = color(palette.selected);

    colors.sidebar = color(palette.sidebar);
    colors.sidebar_foreground = color(palette.ink);
    colors.sidebar_border = color(palette.border);
    colors.popover = color(palette.surface);
    colors.popover_foreground = color(palette.ink);

    colors.secondary = color(palette.surface);
    colors.secondary_foreground = color(palette.ink);
    colors.secondary_hover = color(palette.selected);
    colors.secondary_active = color(palette.selected);
    colors.button = color(palette.surface);
    colors.button_foreground = color(palette.ink);
    colors.button_hover = color(palette.selected);
    colors.button_active = color(palette.selected);

    colors.primary = color(CAPTURE);
    colors.primary_hover = color(CAPTURE);
    colors.primary_active = color(palette.signal);
    colors.primary_foreground = color(CAPTURE_INK);
    colors.button_primary = color(CAPTURE);
    colors.button_primary_hover = color(CAPTURE);
    colors.button_primary_active = color(palette.signal);
    colors.button_primary_foreground = color(CAPTURE_INK);

    colors.danger = color(palette.danger);
    colors.danger_hover = color(palette.danger);
    colors.danger_active = color(palette.danger);
    colors.success = color(palette.success);

    colors.table = color(palette.surface);
    colors.table_head = color(palette.sidebar);
    colors.table_head_foreground = color(palette.muted);
    colors.table_row_border = color(palette.border);
    colors.table_hover = color(palette.surface);
}

/// Declares each control icon once: its name, and its Lucide file under `assets/icons/ui`.
macro_rules! glyphs {
    ($($name:ident => $file:literal),+ $(,)?) => {
        /// An icon on one of Nota's controls.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Glyph {
            $($name),+
        }

        impl IconNamed for Glyph {
            fn path(self) -> SharedString {
                match self {
                    $(Self::$name => concat!("icons/", $file, ".svg").into()),+
                }
            }
        }

        const GLYPH_FILES: &[(&str, &[u8])] = &[
            $((
                concat!("icons/", $file, ".svg"),
                include_bytes!(concat!("../../../assets/icons/ui/", $file, ".svg")),
            )),+
        ];
    };
}

glyphs! {
    Notes => "panel-left",
    NewNote => "plus",
    Settings => "sliders-horizontal",
    Pin => "pin",
    Unpin => "pin-off",
    Delete => "trash",
    Bold => "bold",
    Italic => "italic",
    Heading => "heading-2",
    BulletList => "list",
    Link => "link",
    Strikethrough => "strikethrough",
    TaskList => "list-checks",
    Table => "table",
}

macro_rules! window_icon {
    ($file:literal) => {
        (
            concat!("icons/", $file, ".svg"),
            include_bytes!(concat!("../../../assets/icons/ui/", $file, ".svg")).as_slice(),
        )
    };
}

/// The button icons of the title bar Nota draws on a client-decorated window. The
/// title bar component asks for them by path, so they have no `Glyph`.
const WINDOW_ICON_FILES: &[(&str, &[u8])] = &[
    window_icon!("window-close"),
    window_icon!("window-minimize"),
    window_icon!("window-maximize"),
    window_icon!("window-restore"),
];

fn icon_files() -> impl Iterator<Item = &'static (&'static str, &'static [u8])> {
    GLYPH_FILES.iter().chain(WINDOW_ICON_FILES)
}

/// Serves the embedded control icons to GPUI.
pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        Ok(icon_files()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        Ok(icon_files()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| (*name).into())
            .collect())
    }
}
