use super::*;
pub use material_colors::dynamic_color::Variant as PaletteStyle;
use material_colors::{
    color::Rgb,
    dynamic_color::{DynamicScheme, Platform, SpecVersion},
    scheme::variant::SchemeCmf,
};
use maui::{Global, WindowAppearance, rgb};
use std::time::Duration;

/// Semantic color roles. Each foreground is paired with its own surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorScheme {
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub primary_container: Hsla,
    pub on_primary_container: Hsla,
    pub secondary_container: Hsla,
    pub on_secondary_container: Hsla,
    pub surface: Hsla,
    pub surface_container: Hsla,
    pub surface_container_high: Hsla,
    pub on_surface: Hsla,
    pub on_surface_variant: Hsla,
    pub outline: Hsla,
    pub outline_variant: Hsla,
    pub error: Hsla,
    pub inverse_surface: Hsla,
    pub inverse_on_surface: Hsla,
    pub inverse_primary: Hsla,
    pub secondary: Hsla,
    pub on_secondary: Hsla,
    pub tertiary: Hsla,
    pub on_tertiary: Hsla,
    pub tertiary_container: Hsla,
    pub on_tertiary_container: Hsla,
    pub on_error: Hsla,
    pub error_container: Hsla,
    pub on_error_container: Hsla,
    pub surface_dim: Hsla,
    pub surface_bright: Hsla,
    pub surface_container_lowest: Hsla,
    pub surface_container_low: Hsla,
    pub surface_container_highest: Hsla,
    pub surface_tint: Hsla,
    pub shadow: Hsla,
    pub primary_fixed: Hsla,
    pub primary_fixed_dim: Hsla,
    pub on_primary_fixed: Hsla,
    pub on_primary_fixed_variant: Hsla,
    pub secondary_fixed: Hsla,
    pub secondary_fixed_dim: Hsla,
    pub on_secondary_fixed: Hsla,
    pub on_secondary_fixed_variant: Hsla,
    pub tertiary_fixed: Hsla,
    pub tertiary_fixed_dim: Hsla,
    pub on_tertiary_fixed: Hsla,
    pub on_tertiary_fixed_variant: Hsla,
    pub scrim: Hsla,
}

fn luminance(color: Hsla) -> f32 {
    let c = color.to_rgb();
    let channel = |n: f32| {
        if n <= 0.04045 {
            n / 12.92
        } else {
            ((n + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
}
fn contrasting(c: Hsla) -> Hsla {
    if luminance(c) > 0.179 {
        maui::black()
    } else {
        maui::white()
    }
}

impl ColorScheme {
    pub fn light() -> Self {
        static SCHEME: std::sync::OnceLock<ColorScheme> = std::sync::OnceLock::new();
        *SCHEME.get_or_init(|| Palette::new(rgb(0x6750a4)).resolve(false))
    }
    pub fn dark() -> Self {
        static SCHEME: std::sync::OnceLock<ColorScheme> = std::sync::OnceLock::new();
        *SCHEME.get_or_init(|| Palette::new(rgb(0x6750a4)).resolve(true))
    }
    /// Dynamic Color uses perceptual HCT tones, including fixed and inverse roles.
    pub fn with_accent(self, accent: impl Into<Hsla>) -> Self {
        Palette::new(accent).resolve(luminance(self.surface) < 0.5)
    }

    pub(crate) fn bar_appearance(&self) -> WindowAppearance {
        if luminance(self.surface) > 0.179 {
            WindowAppearance::Light
        } else {
            WindowAppearance::Dark
        }
    }
    pub(crate) fn focus_on(&self, background: Hsla) -> Hsla {
        if background.a < 0.5 {
            self.primary
        } else {
            contrasting(background)
        }
    }
}

/// HCT theme source. Construct once per wallpaper, brand or contrast change.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub seed: Hsla,
    pub style: PaletteStyle,
    pub contrast: f64,
    pub secondary: Option<Hsla>,
    pub watch: bool,
}
impl Palette {
    pub fn new(seed: impl Into<Hsla>) -> Self {
        Self {
            seed: seed.into(),
            style: PaletteStyle::TonalSpot,
            contrast: 0.,
            secondary: None,
            watch: false,
        }
    }
    /// Opt in to the two-source Color, Material and Finish palette.
    pub fn with_secondary(mut self, color: impl Into<Hsla>) -> Self {
        self.secondary = Some(color.into());
        self.style = PaletteStyle::Cmf;
        self
    }
    pub fn resolve(self, dark: bool) -> ColorScheme {
        let source = |c: Hsla| {
            let c = c.to_rgb();
            let u = |n: f32| (n.clamp(0., 1.) * 255.).round() as u8;
            Rgb::new(u(c.r), u(c.g), u(c.b)).into()
        };
        let platform = if self.watch {
            Platform::Watch
        } else {
            Platform::Phone
        };
        let contrast = self
            .contrast
            .is_finite()
            .then(|| self.contrast.clamp(-1., 1.));
        let scheme = if self.style == PaletteStyle::Cmf {
            SchemeCmf::with_sources(
                source(self.seed),
                self.secondary.map(source),
                dark,
                contrast,
                platform,
            )
            .scheme
        } else {
            DynamicScheme::from_spec(
                source(self.seed),
                self.style,
                dark,
                contrast,
                platform,
                SpecVersion::Spec2025,
            )
        };
        let color = |v: Rgb| {
            Hsla::from(rgb((u32::from(v.red) << 16)
                | (u32::from(v.green) << 8)
                | u32::from(v.blue)))
        };
        ColorScheme {
            primary: color(scheme.primary()),
            on_primary: color(scheme.on_primary()),
            primary_container: color(scheme.primary_container()),
            on_primary_container: color(scheme.on_primary_container()),
            secondary_container: color(scheme.secondary_container()),
            on_secondary_container: color(scheme.on_secondary_container()),
            surface: color(scheme.surface()),
            surface_container: color(scheme.surface_container()),
            surface_container_high: color(scheme.surface_container_high()),
            on_surface: color(scheme.on_surface()),
            on_surface_variant: color(scheme.on_surface_variant()),
            outline: color(scheme.outline()),
            outline_variant: color(scheme.outline_variant()),
            error: color(scheme.error()),
            inverse_surface: color(scheme.inverse_surface()),
            inverse_on_surface: color(scheme.inverse_on_surface()),
            inverse_primary: color(scheme.inverse_primary()),
            secondary: color(scheme.secondary()),
            on_secondary: color(scheme.on_secondary()),
            tertiary: color(scheme.tertiary()),
            on_tertiary: color(scheme.on_tertiary()),
            tertiary_container: color(scheme.tertiary_container()),
            on_tertiary_container: color(scheme.on_tertiary_container()),
            on_error: color(scheme.on_error()),
            error_container: color(scheme.error_container()),
            on_error_container: color(scheme.on_error_container()),
            surface_dim: color(scheme.surface_dim()),
            surface_bright: color(scheme.surface_bright()),
            surface_container_lowest: color(scheme.surface_container_lowest()),
            surface_container_low: color(scheme.surface_container_low()),
            surface_container_highest: color(scheme.surface_container_highest()),
            surface_tint: color(scheme.surface_tint()),
            shadow: color(scheme.shadow()),
            primary_fixed: color(scheme.primary_fixed()),
            primary_fixed_dim: color(scheme.primary_fixed_dim()),
            on_primary_fixed: color(scheme.on_primary_fixed()),
            on_primary_fixed_variant: color(scheme.on_primary_fixed_variant()),
            secondary_fixed: color(scheme.secondary_fixed()),
            secondary_fixed_dim: color(scheme.secondary_fixed_dim()),
            on_secondary_fixed: color(scheme.on_secondary_fixed()),
            on_secondary_fixed_variant: color(scheme.on_secondary_fixed_variant()),
            tertiary_fixed: color(scheme.tertiary_fixed()),
            tertiary_fixed_dim: color(scheme.tertiary_fixed_dim()),
            on_tertiary_fixed: color(scheme.on_tertiary_fixed()),
            on_tertiary_fixed_variant: color(scheme.on_tertiary_fixed_variant()),
            scrim: color(scheme.scrim()).opacity(0.32),
        }
    }
}

/// Sizes and tracking in logical pixels before window text scaling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub line_height: f32,
    pub weight: FontWeight,
    pub tracking: f32,
}
pub trait MaterialText: Styled + Sized {
    fn type_style(self, style: TypeStyle) -> Self {
        self.text_size(px(style.size))
            .line_height(px(style.line_height))
            .letter_spacing(px(style.tracking))
            .font_weight(style.weight)
    }
}
impl<T: Styled> MaterialText for T {}

/// The base and emphasized Material type scales use the same sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
    scale_factor: f32,
    scaling: ui::TextScaling,
    pub display_large: TypeStyle,
    pub display_medium: TypeStyle,
    pub display_small: TypeStyle,
    pub headline_large: TypeStyle,
    pub headline_medium: TypeStyle,
    pub headline_small: TypeStyle,
    pub title_large: TypeStyle,
    pub title_medium: TypeStyle,
    pub title_small: TypeStyle,
    pub body_large: TypeStyle,
    pub body_medium: TypeStyle,
    pub body_small: TypeStyle,
    pub label_large: TypeStyle,
    pub label_medium: TypeStyle,
    pub label_small: TypeStyle,
}

impl Default for Typography {
    fn default() -> Self {
        Self::scale_set(false)
    }
}
impl Typography {
    pub fn emphasized() -> Self {
        Self::scale_set(true)
    }
    fn scale_set(emphasis: bool) -> Self {
        let style = |size, line_height, medium, base, emph| TypeStyle {
            size,
            line_height,
            tracking: if emphasis { emph } else { base },
            weight: match (medium, emphasis) {
                (true, true) => FontWeight::BOLD,
                (false, false) => FontWeight::NORMAL,
                _ => FontWeight::MEDIUM,
            },
        };
        Self {
            scale_factor: 1.,
            scaling: Default::default(),
            display_large: style(57., 64., false, -0.2, 0.),
            display_medium: style(45., 52., false, 0., 0.),
            display_small: style(36., 44., false, 0., 0.),
            headline_large: style(32., 40., false, 0., 0.),
            headline_medium: style(28., 36., false, 0., 0.),
            headline_small: style(24., 32., false, 0., 0.),
            title_large: style(22., 28., false, 0., 0.),
            title_medium: style(16., 24., true, 0.2, 0.15),
            title_small: style(14., 20., true, 0.1, 0.1),
            body_large: style(16., 24., false, 0.5, 0.15),
            body_medium: style(14., 20., false, 0.2, 0.25),
            body_small: style(12., 16., false, 0.4, 0.4),
            label_large: style(14., 20., true, 0.1, 0.1),
            label_medium: style(12., 16., true, 0.5, 0.5),
            label_small: style(11., 16., true, 0.5, 0.5),
        }
    }
}
impl Typography {
    fn scale(&mut self, amount: f32, scaling: ui::TextScaling) {
        let desired = if amount.is_finite() && amount > 0. {
            amount
        } else {
            1.
        };
        if desired == self.scale_factor && scaling == self.scaling {
            return;
        }
        for style in [
            &mut self.display_large,
            &mut self.display_medium,
            &mut self.display_small,
            &mut self.headline_large,
            &mut self.headline_medium,
            &mut self.headline_small,
            &mut self.title_large,
            &mut self.title_medium,
            &mut self.title_small,
            &mut self.body_large,
            &mut self.body_medium,
            &mut self.body_small,
            &mut self.label_large,
            &mut self.label_medium,
            &mut self.label_small,
        ] {
            let base = self.scaling.unscale(style.size, self.scale_factor);
            let amount = scaling.scale(base, desired) / style.size.max(f32::EPSILON);
            style.size *= amount;
            style.line_height *= amount;
            style.tracking *= amount;
        }
        self.scaling = scaling;
        self.scale_factor = desired;
    }
}

/// Shape scale. Fully rounded controls derive the radius from their height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corners {
    pub extra_small: f32,
    pub small: f32,
    pub medium: f32,
    pub large: f32,
    pub large_increased: f32,
    pub extra_large: f32,
    pub extra_large_increased: f32,
    pub extra_extra_large: f32,
}
impl Default for Corners {
    fn default() -> Self {
        Self {
            extra_small: 4.,
            small: 8.,
            medium: 12.,
            large: 16.,
            large_increased: 20.,
            extra_large: 28.,
            extra_large_increased: 32.,
            extra_extra_large: 48.,
        }
    }
}
/// Theme values can be edited before calling [Theme::install].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub colors: ColorScheme,
    pub typography: Typography,
    pub emphasized: Typography,
    pub corners: Corners,
    pub high_contrast: bool,
    pub hover_opacity: f32,
    pub pressed_opacity: f32,
    pub motion: MotionScheme,
    pub buttons: ButtonTheme,
    pub input: InputDecorationTheme,
    pub cards: CardTheme,
    pub chips: ChipTheme,
    pub dialogs: DialogTheme,
    pub navigation_bar: NavigationBarTheme,
    pub navigation_rail: NavigationRailTheme,
    pub sliders: SliderTheme,
    pub list_tiles: ListTileTheme,
    pub selection: SelectionTheme,
    pub menus: MenuTheme,
    pub tabs: TabBarTheme,
    pub drawers: DrawerTheme,
    pub app_bars: AppBarTheme,
    pub sheets: BottomSheetTheme,
    pub snackbars: SnackbarTheme,
    pub tooltips: TooltipTheme,
    pub tables: DataTableTheme,
    pub progress: ProgressIndicatorTheme,
    pub loading: LoadingIndicatorTheme,
    pub scrollbars: ScrollbarTheme,
    pub search: SearchBarTheme,
    pub pickers: PickerTheme,
    pub tap_target: TapTargetSize,
    pub splash: SplashStyle,
    pub text_scaling: ui::TextScaling,
    pub elevation: bool,
}

/// Supply both appearances or pin one by using [Theme::install].
#[derive(Clone, Copy, PartialEq)]
pub struct Themes {
    pub light: Theme,
    pub dark: Theme,
}
impl Global for Themes {}
impl Default for Themes {
    fn default() -> Self {
        Self {
            light: Theme::light(),
            dark: Theme::dark(),
        }
    }
}
impl Themes {
    /// Generate once when a dynamic accent changes, outside the rendering path.
    pub fn from_seed(seed: impl Into<Hsla>) -> Self {
        Self::from_palette(Palette::new(seed))
    }
    pub fn from_palette(palette: Palette) -> Self {
        let mut t = Self::default();
        t.light.colors = palette.resolve(false);
        t.dark.colors = palette.resolve(true);
        t
    }
    /// Override both appearances for this subtree, including its overlays.
    pub fn scope(self, child: impl IntoElement) -> ui::Scope {
        ui::scope(self, child)
    }

    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
}
impl Theme {
    pub fn light() -> Self {
        Self {
            colors: ColorScheme::light(),
            typography: Typography::default(),
            emphasized: Typography::emphasized(),
            corners: Corners::default(),
            high_contrast: false,
            hover_opacity: 0.08,
            pressed_opacity: 0.10,
            motion: MotionScheme::expressive(),
            buttons: ButtonTheme::default(),
            input: Default::default(),
            cards: Default::default(),
            chips: Default::default(),
            dialogs: Default::default(),
            navigation_bar: Default::default(),
            navigation_rail: Default::default(),
            sliders: Default::default(),
            list_tiles: Default::default(),
            selection: Default::default(),
            menus: Default::default(),
            tabs: Default::default(),
            drawers: Default::default(),
            app_bars: Default::default(),
            sheets: Default::default(),
            snackbars: Default::default(),
            tooltips: Default::default(),
            tables: Default::default(),
            progress: Default::default(),
            loading: Default::default(),
            scrollbars: Default::default(),
            search: Default::default(),
            pickers: Default::default(),
            tap_target: Default::default(),
            splash: Default::default(),
            text_scaling: Default::default(),
            elevation: true,
        }
    }
    pub fn dark() -> Self {
        Self {
            colors: ColorScheme::dark(),
            ..Self::light()
        }
    }
    pub fn install(self, cx: &mut App) {
        Themes {
            light: self,
            dark: self,
        }
        .install(cx)
    }
    /// Pin a subtree to this theme. Resolved text sizes are not scaled twice.
    pub fn scope(self, child: impl IntoElement) -> ui::Scope {
        Themes {
            light: self,
            dark: self,
        }
        .scope(child)
    }
    pub(crate) fn base<'a>(w: &'a Window, cx: &'a App) -> &'a Self {
        static DEFAULT: std::sync::LazyLock<Themes> = std::sync::LazyLock::new(Themes::default);
        let themes = w
            .inherited::<Themes>()
            .or_else(|| cx.try_global::<Themes>())
            .unwrap_or(&DEFAULT);
        match w.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => &themes.dark,
            _ => &themes.light,
        }
    }
    /// Resolve per window so light and dark windows can coexist.
    pub fn current(w: &Window, cx: &App) -> Self {
        let mut t = *Self::base(w, cx);
        merge_components(&mut t, w);
        t.motion = t.motion.resolve(w.inherited::<MotionScheme>().copied());
        let p = w.system_preferences();
        if t.tap_target == TapTargetSize::Platform
            && matches!(
                cx.platform_info().os,
                maui::OperatingSystem::Android
                    | maui::OperatingSystem::Ios
                    | maui::OperatingSystem::Ohos
            )
        {
            t.tap_target = TapTargetSize::Padded;
        }
        t.high_contrast |= p.high_contrast;
        if t.high_contrast {
            t.colors.outline = t.colors.on_surface;
            t.colors.on_surface_variant = t.colors.on_surface;
            t.colors.outline_variant = t.colors.on_surface;
        }
        if p.reduce_motion || cx.reduce_motion() {
            t.motion = MotionScheme::disabled();
        }
        t.typography.scale(p.text_scale, t.text_scaling);
        t.emphasized.scale(p.text_scale, t.text_scaling);
        t
    }
}

/// Use a larger target on touch-first hosts without changing desktop density.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TapTargetSize {
    #[default]
    Platform,
    Padded,
    Compact,
}
impl Theme {
    /// Preserve the requested foreground unless high contrast needs a stronger pair.
    pub fn foreground_on(&self, foreground: Hsla, background: Hsla) -> Hsla {
        if self.high_contrast {
            self.contrasting_foreground(foreground, background)
        } else {
            foreground
        }
    }
    pub(crate) fn contrasting_foreground(&self, foreground: Hsla, background: Hsla) -> Hsla {
        let surface = self.colors.surface.blend(background);
        let a = luminance(surface) + 0.05;
        let b = luminance(surface.blend(foreground)) + 0.05;
        if a.max(b) / a.min(b) >= 4.5 {
            foreground
        } else {
            contrasting(surface)
        }
    }
    pub fn minimum_target(&self) -> f32 {
        match self.tap_target {
            TapTargetSize::Padded => 48.,
            TapTargetSize::Platform
                if cfg!(any(
                    target_os = "ios",
                    target_os = "android",
                    target_env = "ohos",
                    target_os = "wasi"
                )) =>
            {
                48.
            }
            _ => 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplashStyle {
    #[default]
    Ripple,
    None,
}

// Merge individual overrides so that e.g. a local radius preserves an
// ancestor's colours. A component override always wins over the global style.
macro_rules! component_themes {
    ($($field:ident: $name:ident { $($prop:ident: $ty:ty),+ }),+ $(,)?) => {
        $(#[derive(Clone,Copy,Debug,Default,PartialEq)]
        pub struct $name {$(pub $prop: Option<$ty>,)+}
        impl $name {
            pub fn scope(self,child:impl IntoElement)->ui::Scope {ui::scope(self,child)}
            pub fn merge(self,local:Self)->Self{Self{$($prop:local.$prop.or(self.$prop),)+}}
        })+
        fn merge_components(t:&mut Theme,w:&Window){
            $(for local in w.inherited_values::<$name>(){t.$field=t.$field.merge(*local);})+
        }
    };
}
/// Optional overrides while the pointer is over a scrollbar or dragging its thumb.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct ScrollbarStyle {
    pub thumb: Option<Hsla>,
    pub track: Option<Hsla>,
    pub thickness: Option<f32>,
}
component_themes! {
    buttons: ButtonTheme { size:ButtonSize,shape:ButtonShape,style:ButtonStyle,icon_width:IconWidth,fab_size:FabSize,fab_color:FabColor,fill:(Hsla,Hsla) },
    input: InputDecorationTheme { fill:Hsla, focus:Hsla, radius:f32 },
    cards: CardTheme { background:Hsla, foreground:Hsla, radius:f32 },
    chips: ChipTheme { background:Hsla, selected:Hsla, radius:f32 },
    dialogs: DialogTheme { background:Hsla, radius:f32, max_width:f32 },
    navigation_bar: NavigationBarTheme { background:Hsla, indicator:Hsla },
    navigation_rail: NavigationRailTheme { background:Hsla, indicator:Hsla },
    sliders: SliderTheme { active:Hsla, inactive:Hsla },
    list_tiles: ListTileTheme { selected:Hsla, foreground:Hsla, min_height:f32 },
    selection: SelectionTheme { active:Hsla, inactive:Hsla, error:Hsla, switch_style:SwitchStyle },
    menus: MenuTheme { background:Hsla, selected:Hsla, row_height:f32 },
    tabs: TabBarTheme { indicator:Hsla, height:f32 },
    drawers: DrawerTheme { background:Hsla, indicator:Hsla, width:f32 },
    app_bars: AppBarTheme { background:Hsla, elevated:Hsla, foreground:Hsla },
    sheets: BottomSheetTheme { background:Hsla, radius:f32, max_width:f32 },
    snackbars: SnackbarTheme { background:Hsla, foreground:Hsla, action:Hsla, duration:Duration },
    tooltips: TooltipTheme { background:Hsla, foreground:Hsla, delay:Duration, duration:Duration, visible:bool },
    tables: DataTableTheme { header:Hsla, selected:Hsla, row_height:f32 },
    progress: ProgressIndicatorTheme { active:Hsla, track:Hsla },
    loading: LoadingIndicatorTheme { active:Hsla, container:Hsla, size:f32 },
    scrollbars: ScrollbarTheme { thumb:Hsla, track:Hsla, thickness:f32, min_length:f32, fade_duration:Duration, leading:bool, hovered:ScrollbarStyle, dragged:ScrollbarStyle },
    search: SearchBarTheme { background:Hsla, radius:f32 },
    pickers: PickerTheme { selected:Hsla, foreground:Hsla, day_height:f32 },
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn high_contrast_keeps_interactive_text_legible_on_state_layers() {
        for seed in [0, 0xffffff, 0x808080, 0xffda00, 0x0000ff, 0x6750a4] {
            let themes = Themes::from_seed(rgb(seed));
            for mut theme in [themes.light, themes.dark] {
                let c = theme.colors;
                assert_eq!(theme.foreground_on(c.primary, c.primary), c.primary);
                theme.high_contrast = true;
                for (fg, bg) in [
                    (c.on_primary, c.primary),
                    (c.primary, maui::transparent_black()),
                    (c.on_surface_variant, c.surface_container_highest),
                    (c.on_secondary_container, c.secondary_container),
                    (c.inverse_on_surface, c.inverse_surface),
                    (c.on_error, c.error),
                    (c.error, c.error_container),
                    (c.primary, c.primary),
                    (c.on_surface.opacity(0.1), c.surface),
                ] {
                    let ink = theme.foreground_on(fg, bg);
                    for amount in [0., theme.hover_opacity, theme.pressed_opacity] {
                        let layer = bg.blend(ink.opacity(amount));
                        let surface = c.surface.blend(layer);
                        let foreground = surface.blend(theme.foreground_on(ink, layer));
                        let a = luminance(surface) + 0.05;
                        let b = luminance(foreground) + 0.05;
                        assert!(
                            a.max(b) / a.min(b) >= 4.5,
                            "{seed:x} {fg:?} {bg:?} {amount}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn generated_roles_keep_contrast_across_seeds_and_modes() {
        for seed in [0, 0xffffff, 0xffff00, 0x0000ff, 0x00ff00, 0xef4567] {
            let themes = Themes::from_seed(rgb(seed));
            for t in [themes.light, themes.dark] {
                let c = t.colors;
                for (fg, bg) in [
                    (c.primary, c.surface),
                    (c.on_primary, c.primary),
                    (c.on_secondary, c.secondary),
                    (c.on_tertiary, c.tertiary),
                    (c.on_primary_fixed_variant, c.primary_fixed_dim),
                    (c.on_secondary_container, c.secondary_container),
                    (c.on_error_container, c.error_container),
                    (c.on_surface_variant, c.surface_container_highest),
                    (c.inverse_primary, c.inverse_surface),
                ] {
                    let (a, b) = (luminance(fg) + 0.05, luminance(bg) + 0.05);
                    assert!(a.max(b) / a.min(b) >= 4.5, "{seed:x} {fg:?} {bg:?}");
                }
            }
        }
    }
}

/// Optional root for a Material subtree. Navigation and notifications use
/// the enclosing MAUI window, so there is no second application lifecycle.
#[derive(maui::IntoElement)]
pub struct MaterialApp {
    child: AnyElement,
    themes: Option<Themes>,
    labels: Option<MaterialStrings>,
    font: Option<maui::Font>,
}
impl MaterialApp {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
            themes: None,
            labels: None,
            font: None,
        }
    }
    pub fn themes(mut self, themes: Themes) -> Self {
        self.themes = Some(themes);
        self
    }
    pub fn strings(mut self, labels: MaterialStrings) -> Self {
        self.labels = Some(labels);
        self
    }
    pub fn font(mut self, font: maui::Font) -> Self {
        self.font = Some(font);
        self
    }
}
impl RenderOnce for MaterialApp {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut body = div()
            .size_full()
            .when_some(self.font, |el, font| el.font(font))
            .child(self.child)
            .into_any_element();
        if let Some(labels) = self.labels {
            body = labels.scope(body).into_any_element()
        }
        if let Some(themes) = self.themes {
            body = themes.scope(body).into_any_element()
        }
        body
    }
}
