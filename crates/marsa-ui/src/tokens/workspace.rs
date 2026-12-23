//! Shared logical geometry for the proposed shell and resource views.
//! Keep hit regions stable while trading spare vertical space for more rows.
use super::scale::Space;
use crate::preferences::PageCorners;

/// Corner radius for buttons, fields and their attached menus.
pub const CONTROL_RADIUS: f32 = 14.;

/// Outer radius of the workspace page in logical pixels. Scale this same
/// geometry down for the style picker, without changing control radii.
pub const fn page_radius(corners: PageCorners) -> f32 {
    match corners {
        PageCorners::Subtle => 14.,
        PageCorners::Balanced => 26.,
        PageCorners::Soft => 36.,
    }
}

/// Session-wide resource spacing. Airy is the first design study.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Density {
    /// Extra room for reading a short inventory.
    Airy,
    /// Default for review.
    #[default]
    Comfortable,
    /// Optimized for large inventories.
    Compact,
}

impl Density {
    /// Uniform list measurement and group height must agree.
    pub const fn row(self) -> f32 {
        match self {
            Self::Airy => 56.,
            Self::Comfortable => Space::S48.pixels(),
            Self::Compact => Space::S36.pixels(),
        }
    }

    /// Insets shared by page titles, toolbars and data.
    pub const fn inset(self) -> f32 {
        match self {
            Self::Airy => Space::S32.pixels(),
            Self::Comfortable => Space::S24.pixels(),
            Self::Compact => Space::S16.pixels(),
        }
    }

    /// The navigation column remains independent from table measurement.
    pub const fn rail(self) -> f32 {
        match self {
            Self::Airy => 248.,
            Self::Comfortable => 232.,
            Self::Compact => 208.,
        }
    }

    /// Increase information density without shrinking the type or icon targets.
    pub const fn toggle(self) -> Self {
        match self {
            Self::Compact => Self::Comfortable,
            _ => Self::Compact,
        }
    }
}

/// Adaptive columns measured against the logical window, including a full rail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Columns {
    /// Creation age is secondary to identity and state.
    pub age: bool,
    /// Published ports.
    pub ports: bool,
    /// Abbreviated ID. Full IDs remain available in details.
    pub id: bool,
    /// Width reserved for lifecycle and health labels.
    pub state: u16,
}

impl Columns {
    /// Resolve header and row geometry together, before viewport construction.
    pub fn for_width(width: f32, density: Density) -> Self {
        Self {
            age: width >= 1120.,
            ports: true,
            id: width >= 1360. && density != Density::Airy,
            state: if width >= 1200. { 212 } else { 152 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constrained_widths_keep_essential_columns_and_targets() {
        for d in [Density::Comfortable, Density::Compact, Density::Airy] {
            assert!(d.row() >= 36.);
            for width in [960., 1024., 1120., 1280., 1360., 1440., 1920., 2560.] {
                let cols = Columns::for_width(width, d);
                assert!(!cols.id || cols.age);
                let fixed = d.rail()
                    + d.inset() * 2.
                    + 28.
                    + cols.state as f32
                    + 112.
                    + 80.
                    + 80.
                    + if cols.age { 78. } else { 0. }
                    + if cols.id { 108. } else { 0. };
                assert!(width - fixed >= 192.);
            }
        }
    }
}
