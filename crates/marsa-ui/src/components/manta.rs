//! Local engine artwork. The supplied name layer includes optical spacing.
//! Only the ray changes across engine states, in either reading direction.

use crate::{Locale, direction::row_for};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ImgResourceLoader, IntoElement, ParentElement,
    Resource, Styled, Window, canvas, div, img, px,
};
use std::time::Duration;

const HEIGHT: f32 = 44.;
const RAY_WIDTH: f32 = 52.;
const NAME_WIDTH: f32 = 84.;

/// Width reserved by the horizontal navigation during sidebar transitions.
pub const fn width(compact: bool) -> f32 {
    if compact {
        HEIGHT
    } else {
        RAY_WIDTH + NAME_WIDTH
    }
}

/// Motion is independent of the engine's running state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Manta {
    /// Animated running ray.
    Swimming,
    /// Running with motion suppressed.
    Rest,
    /// Grey artwork when the local engine is not running.
    Stopped,
}

impl Manta {
    fn ray(self, compact: bool) -> &'static str {
        match (compact, self) {
            (false, Self::Swimming) => "marsa/status/expanded/manta-running.webp",
            (false, Self::Rest) => "marsa/status/expanded/manta-rest.png",
            (false, Self::Stopped) => "marsa/status/expanded/manta-stopped.png",
            (true, Self::Swimming) => "marsa/status/compact/manta-running.webp",
            (true, Self::Rest) => "marsa/status/compact/manta-rest.png",
            (true, Self::Stopped) => "marsa/status/compact/manta-stopped.png",
        }
    }

    /// Use the same local state for non-animated context and status slots.
    pub fn still(self, compact: bool) -> &'static str {
        match self {
            Self::Swimming | Self::Rest => Self::Rest.ray(compact),
            Self::Stopped => Self::Stopped.ray(compact),
        }
    }

    // The default multi-frame img requests a draw at display refresh rate.
    // Use its decoder and a single GPUI step per authored frame instead.
    fn render_ray(self, compact: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let still = self.still(compact);
        let slot = div()
            .w(px(if compact { HEIGHT } else { RAY_WIDTH }))
            .h(px(HEIGHT))
            .flex_shrink_0();
        if self == Self::Swimming
            && let Some(Ok(data)) = window
                .use_asset::<ImgResourceLoader>(&Resource::Embedded(self.ray(compact).into()), cx)
            && data.frame_count() > 1
        {
            // The brand export verifies a uniform 85 ms delay for both sizes.
            let frames = data.frame_count();
            let duration = Duration::from(data.delay(0)) * frames as u32;
            return slot
                .with_animation(
                    ("sidebar-manta", usize::from(compact)),
                    Animation::new(duration).with_steps(frames),
                    move |slot, progress| {
                        let Some(index) = frame_index(progress, frames) else {
                            return slot.child(img(still).size_full());
                        };
                        let data = data.clone();
                        slot.child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let _ = window.paint_image(
                                        bounds,
                                        bounds,
                                        Default::default(),
                                        data,
                                        index,
                                        false,
                                    );
                                },
                            )
                            .size_full(),
                        )
                    },
                )
                .into_any_element();
        }
        slot.child(img(still).size_full()).into_any_element()
    }

    /// One passive image row. The caller supplies its localized accessible
    /// name and state. Only the visible size of the ray is decoded.
    pub fn row(
        self,
        locale: Locale,
        dark: bool,
        compact: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let row = row_for(locale)
            .w(px(width(compact)))
            .h(px(HEIGHT))
            .flex_shrink_0()
            .child(self.render_ray(compact, window, cx));
        if compact {
            return row;
        }
        row.child(
            img(name(locale, dark))
                .w(px(NAME_WIDTH))
                .h(px(HEIGHT))
                .flex_shrink_0(),
        )
    }
}

// GPUI steps report i / count. Rounding recovers the original index even
// when that fraction is not exactly representable in a float.
fn frame_index(progress: f32, count: usize) -> Option<usize> {
    let index = (progress * count as f32).round() as usize;
    (index < count).then_some(index)
}

fn name(locale: Locale, dark: bool) -> &'static str {
    match (locale, dark) {
        (Locale::EnglishUs, false) => "marsa/status/name/en-light.svg",
        (Locale::EnglishUs, true) => "marsa/status/name/en-dark.svg",
        (Locale::Arabic, false) => "marsa/status/name/ar-light.svg",
        (Locale::Arabic, true) => "marsa/status/name/ar-dark.svg",
    }
}

#[cfg(all(test, feature = "design-preview"))]
mod tests {
    use super::*;
    use crate::assets::MarsaAssets;
    use gpui::AssetSource as _;

    #[test]
    fn one_step_per_webp_frame_then_return_to_still_artwork() {
        for frame in 0..40 {
            assert_eq!(frame_index(frame as f32 / 40., 40), Some(frame));
        }
        assert_eq!(frame_index(1., 40), None);
    }

    #[test]
    fn status_layers_use_the_desktop_artwork_in_reading_order() {
        assert_eq!(width(false), 136.);
        assert_eq!(width(true), 44.);
        for (locale, lang) in [(Locale::Arabic, "ar"), (Locale::EnglishUs, "en")] {
            for (dark, theme) in [(true, "dark"), (false, "light")] {
                let key = name(locale, dark);
                assert_eq!(key, format!("marsa/status/name/{lang}-{theme}.svg"));
                assert!(MarsaAssets.load(key).unwrap().is_some());
            }
        }
        for (compact, size) in [(true, "compact"), (false, "expanded")] {
            assert_eq!(Manta::Stopped.still(compact), Manta::Stopped.ray(compact));
            assert_eq!(Manta::Swimming.still(compact), Manta::Rest.ray(compact));
            for (state, file) in [
                (Manta::Swimming, "running.webp"),
                (Manta::Rest, "rest.png"),
                (Manta::Stopped, "stopped.png"),
            ] {
                assert_eq!(
                    state.ray(compact),
                    format!("marsa/status/{size}/manta-{file}")
                );
            }
        }
    }
}
