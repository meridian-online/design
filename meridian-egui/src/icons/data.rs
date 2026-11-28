//! Generated Tabler icon path constants — do not edit by hand.
//!
//! source: @tabler/icons 3.45.0, outline style (24×24 grid, stroke-width 2)
//!
//! Regenerate with the committed `gen-tabler-icons` bin (the manifest header
//! carries the full refresh command); `tests/icon_drift.rs` fails when this
//! file and `tabler.manifest` disagree.
//!
//! Icon artwork: Tabler Icons — MIT — © Paweł Kuna and contributors —
//! <https://tabler.io/icons>.

// Arc→cubic conversion emits whatever coordinates the maths produces; some
// happen to approximate well-known constants, which means nothing here.
#![allow(clippy::approx_constant)]

use kurbo::{PathEl, Point};

use super::Icon;

/// Tabler outline `abc`.
#[rustfmt::skip]
pub const ABC: Icon = Icon {
    name: "abc",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 16.0)),
        PathEl::LineTo(Point::new(3.0, 10.0)),
        PathEl::CurveTo(Point::new(3.0, 8.895431), Point::new(3.895431, 8.0), Point::new(5.0, 8.0)),
        PathEl::CurveTo(Point::new(6.104569, 8.0), Point::new(7.0, 8.895431), Point::new(7.0, 10.0)),
        PathEl::LineTo(Point::new(7.0, 16.0)),
        PathEl::MoveTo(Point::new(3.0, 13.0)),
        PathEl::LineTo(Point::new(7.0, 13.0)),
        PathEl::MoveTo(Point::new(10.0, 8.0)),
        PathEl::LineTo(Point::new(10.0, 14.0)),
        PathEl::CurveTo(Point::new(10.0, 15.104569), Point::new(10.895431, 16.0), Point::new(12.0, 16.0)),
        PathEl::CurveTo(Point::new(13.104569, 16.0), Point::new(14.0, 15.104569), Point::new(14.0, 14.0)),
        PathEl::LineTo(Point::new(14.0, 13.0)),
        PathEl::CurveTo(Point::new(14.0, 11.895431), Point::new(13.104569, 11.0), Point::new(12.0, 11.0)),
        PathEl::CurveTo(Point::new(10.895431, 11.0), Point::new(10.0, 11.895431), Point::new(10.0, 13.0)),
        PathEl::LineTo(Point::new(10.0, 14.0)),
        PathEl::MoveTo(Point::new(20.732, 12.0)),
        PathEl::CurveTo(Point::new(20.279372, 11.216117), Point::new(19.356688, 10.833958), Point::new(18.482355, 11.068238)),
        PathEl::CurveTo(Point::new(17.608023, 11.302518), Point::new(17.00004, 12.094824), Point::new(17.0, 13.0)),
        PathEl::LineTo(Point::new(17.0, 14.0)),
        PathEl::CurveTo(Point::new(17.000184, 14.902898), Point::new(17.605297, 15.693708), Point::new(18.476747, 15.929931)),
        PathEl::CurveTo(Point::new(19.348196, 16.166153), Point::new(20.269852, 15.789201), Point::new(20.726, 15.01)),
    ],
};

/// Tabler outline `adjustments`.
#[rustfmt::skip]
pub const ADJUSTMENTS: Icon = Icon {
    name: "adjustments",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 10.0)),
        PathEl::CurveTo(Point::new(4.0, 11.104569), Point::new(4.895431, 12.0), Point::new(6.0, 12.0)),
        PathEl::CurveTo(Point::new(7.104569, 12.0), Point::new(8.0, 11.104569), Point::new(8.0, 10.0)),
        PathEl::CurveTo(Point::new(8.0, 8.895431), Point::new(7.104569, 8.0), Point::new(6.0, 8.0)),
        PathEl::CurveTo(Point::new(4.895431, 8.0), Point::new(4.0, 8.895431), Point::new(4.0, 10.0)),
        PathEl::MoveTo(Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(6.0, 8.0)),
        PathEl::MoveTo(Point::new(6.0, 12.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::MoveTo(Point::new(10.0, 16.0)),
        PathEl::CurveTo(Point::new(10.0, 17.104569), Point::new(10.895431, 18.0), Point::new(12.0, 18.0)),
        PathEl::CurveTo(Point::new(13.104569, 18.0), Point::new(14.0, 17.104569), Point::new(14.0, 16.0)),
        PathEl::CurveTo(Point::new(14.0, 14.895431), Point::new(13.104569, 14.0), Point::new(12.0, 14.0)),
        PathEl::CurveTo(Point::new(10.895431, 14.0), Point::new(10.0, 14.895431), Point::new(10.0, 16.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 14.0)),
        PathEl::MoveTo(Point::new(12.0, 18.0)),
        PathEl::LineTo(Point::new(12.0, 20.0)),
        PathEl::MoveTo(Point::new(16.0, 7.0)),
        PathEl::CurveTo(Point::new(16.0, 8.104569), Point::new(16.895431, 9.0), Point::new(18.0, 9.0)),
        PathEl::CurveTo(Point::new(19.104569, 9.0), Point::new(20.0, 8.104569), Point::new(20.0, 7.0)),
        PathEl::CurveTo(Point::new(20.0, 5.895431), Point::new(19.104569, 5.0), Point::new(18.0, 5.0)),
        PathEl::CurveTo(Point::new(16.895431, 5.0), Point::new(16.0, 5.895431), Point::new(16.0, 7.0)),
        PathEl::MoveTo(Point::new(18.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 5.0)),
        PathEl::MoveTo(Point::new(18.0, 9.0)),
        PathEl::LineTo(Point::new(18.0, 20.0)),
    ],
};

/// Tabler outline `alert-triangle`.
#[rustfmt::skip]
pub const ALERT_TRIANGLE: Icon = Icon {
    name: "alert-triangle",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::MoveTo(Point::new(10.363, 3.591)),
        PathEl::LineTo(Point::new(2.257, 17.125)),
        PathEl::CurveTo(Point::new(1.916961, 17.713865), Point::new(1.914885, 18.438931), Point::new(2.251546, 19.029734)),
        PathEl::CurveTo(Point::new(2.588207, 19.620537), Point::new(3.213051, 19.988361), Point::new(3.893, 19.996)),
        PathEl::LineTo(Point::new(20.107, 19.996)),
        PathEl::CurveTo(Point::new(20.786639, 19.98816), Point::new(21.411141, 19.620475), Point::new(21.747739, 19.02999)),
        PathEl::CurveTo(Point::new(22.084336, 18.439504), Point::new(22.082532, 17.714803), Point::new(21.743, 17.126)),
        PathEl::LineTo(Point::new(13.637, 3.59)),
        PathEl::CurveTo(Point::new(13.290142, 3.017486), Point::new(12.66939, 2.66778), Point::new(12.0, 2.66778)),
        PathEl::CurveTo(Point::new(11.33061, 2.66778), Point::new(10.709858, 3.017486), Point::new(10.363, 3.59)),
        PathEl::MoveTo(Point::new(12.0, 16.0)),
        PathEl::LineTo(Point::new(12.01, 16.0)),
    ],
};

/// Tabler outline `arrow-back-up`.
#[rustfmt::skip]
pub const ARROW_BACK_UP: Icon = Icon {
    name: "arrow-back-up",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 14.0)),
        PathEl::LineTo(Point::new(5.0, 10.0)),
        PathEl::LineTo(Point::new(9.0, 6.0)),
        PathEl::MoveTo(Point::new(5.0, 10.0)),
        PathEl::LineTo(Point::new(16.0, 10.0)),
        PathEl::CurveTo(Point::new(18.209139, 10.0), Point::new(20.0, 11.790861), Point::new(20.0, 14.0)),
        PathEl::CurveTo(Point::new(20.0, 16.209139), Point::new(18.209139, 18.0), Point::new(16.0, 18.0)),
        PathEl::LineTo(Point::new(15.0, 18.0)),
    ],
};

/// Tabler outline `arrows-join`.
#[rustfmt::skip]
pub const ARROWS_JOIN: Icon = Icon {
    name: "arrows-join",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 7.0)),
        PathEl::LineTo(Point::new(8.0, 7.0)),
        PathEl::LineTo(Point::new(11.5, 12.0)),
        PathEl::LineTo(Point::new(21.0, 12.0)),
        PathEl::MoveTo(Point::new(3.0, 17.0)),
        PathEl::LineTo(Point::new(8.0, 17.0)),
        PathEl::LineTo(Point::new(11.495, 12.0)),
        PathEl::MoveTo(Point::new(18.0, 15.0)),
        PathEl::LineTo(Point::new(21.0, 12.0)),
        PathEl::LineTo(Point::new(18.0, 9.0)),
    ],
};

/// Tabler outline `arrows-sort`.
#[rustfmt::skip]
pub const ARROWS_SORT: Icon = Icon {
    name: "arrows-sort",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 9.0)),
        PathEl::LineTo(Point::new(7.0, 5.0)),
        PathEl::LineTo(Point::new(11.0, 9.0)),
        PathEl::MoveTo(Point::new(7.0, 5.0)),
        PathEl::LineTo(Point::new(7.0, 19.0)),
        PathEl::MoveTo(Point::new(21.0, 15.0)),
        PathEl::LineTo(Point::new(17.0, 19.0)),
        PathEl::LineTo(Point::new(13.0, 15.0)),
        PathEl::MoveTo(Point::new(17.0, 19.0)),
        PathEl::LineTo(Point::new(17.0, 5.0)),
    ],
};

/// Tabler outline `axis-x`.
#[rustfmt::skip]
pub const AXIS_X: Icon = Icon {
    name: "axis-x",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 13.0)),
        PathEl::LineTo(Point::new(4.0, 13.01)),
        PathEl::MoveTo(Point::new(4.0, 9.0)),
        PathEl::LineTo(Point::new(4.0, 9.01)),
        PathEl::MoveTo(Point::new(4.0, 5.0)),
        PathEl::LineTo(Point::new(4.0, 5.01)),
        PathEl::MoveTo(Point::new(17.0, 20.0)),
        PathEl::LineTo(Point::new(20.0, 17.0)),
        PathEl::LineTo(Point::new(17.0, 14.0)),
        PathEl::MoveTo(Point::new(4.0, 17.0)),
        PathEl::LineTo(Point::new(20.0, 17.0)),
    ],
};

/// Tabler outline `axis-y`.
#[rustfmt::skip]
pub const AXIS_Y: Icon = Icon {
    name: "axis-y",
    els: &[
        PathEl::MoveTo(Point::new(11.0, 20.0)),
        PathEl::LineTo(Point::new(10.99, 20.0)),
        PathEl::MoveTo(Point::new(15.0, 20.0)),
        PathEl::LineTo(Point::new(14.99, 20.0)),
        PathEl::MoveTo(Point::new(19.0, 20.0)),
        PathEl::LineTo(Point::new(18.99, 20.0)),
        PathEl::MoveTo(Point::new(4.0, 7.0)),
        PathEl::LineTo(Point::new(7.0, 4.0)),
        PathEl::LineTo(Point::new(10.0, 7.0)),
        PathEl::MoveTo(Point::new(7.0, 20.0)),
        PathEl::LineTo(Point::new(7.0, 4.0)),
    ],
};

/// Tabler outline `barcode`.
#[rustfmt::skip]
pub const BARCODE: Icon = Icon {
    name: "barcode",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 7.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 4.895431), Point::new(4.895431, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(8.0, 4.0)),
        PathEl::MoveTo(Point::new(4.0, 17.0)),
        PathEl::LineTo(Point::new(4.0, 18.0)),
        PathEl::CurveTo(Point::new(4.0, 19.104569), Point::new(4.895431, 20.0), Point::new(6.0, 20.0)),
        PathEl::LineTo(Point::new(8.0, 20.0)),
        PathEl::MoveTo(Point::new(16.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(19.104569, 4.0), Point::new(20.0, 4.895431), Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 7.0)),
        PathEl::MoveTo(Point::new(16.0, 20.0)),
        PathEl::LineTo(Point::new(18.0, 20.0)),
        PathEl::CurveTo(Point::new(19.104569, 20.0), Point::new(20.0, 19.104569), Point::new(20.0, 18.0)),
        PathEl::LineTo(Point::new(20.0, 17.0)),
        PathEl::MoveTo(Point::new(5.0, 11.0)),
        PathEl::LineTo(Point::new(6.0, 11.0)),
        PathEl::LineTo(Point::new(6.0, 13.0)),
        PathEl::LineTo(Point::new(5.0, 13.0)),
        PathEl::LineTo(Point::new(5.0, 11.0)),
        PathEl::MoveTo(Point::new(10.0, 11.0)),
        PathEl::LineTo(Point::new(10.0, 13.0)),
        PathEl::MoveTo(Point::new(14.0, 11.0)),
        PathEl::LineTo(Point::new(15.0, 11.0)),
        PathEl::LineTo(Point::new(15.0, 13.0)),
        PathEl::LineTo(Point::new(14.0, 13.0)),
        PathEl::LineTo(Point::new(14.0, 11.0)),
        PathEl::MoveTo(Point::new(19.0, 11.0)),
        PathEl::LineTo(Point::new(19.0, 13.0)),
    ],
};

/// Tabler outline `bookmark`.
#[rustfmt::skip]
pub const BOOKMARK: Icon = Icon {
    name: "bookmark",
    els: &[
        PathEl::MoveTo(Point::new(18.0, 7.0)),
        PathEl::LineTo(Point::new(18.0, 21.0)),
        PathEl::LineTo(Point::new(12.0, 17.0)),
        PathEl::LineTo(Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(6.0, 7.0)),
        PathEl::CurveTo(Point::new(6.0, 4.790861), Point::new(7.790861, 3.0), Point::new(10.0, 3.0)),
        PathEl::LineTo(Point::new(14.0, 3.0)),
        PathEl::CurveTo(Point::new(16.209139, 3.0), Point::new(18.0, 4.790861), Point::new(18.0, 7.0)),
    ],
};

/// Tabler outline `braces`.
#[rustfmt::skip]
pub const BRACES: Icon = Icon {
    name: "braces",
    els: &[
        PathEl::MoveTo(Point::new(7.0, 4.0)),
        PathEl::CurveTo(Point::new(5.895431, 4.0), Point::new(5.0, 4.895431), Point::new(5.0, 6.0)),
        PathEl::LineTo(Point::new(5.0, 9.0)),
        PathEl::CurveTo(Point::new(5.0, 10.656854), Point::new(4.104569, 12.0), Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(4.104569, 12.0), Point::new(5.0, 13.343146), Point::new(5.0, 15.0)),
        PathEl::LineTo(Point::new(5.0, 18.0)),
        PathEl::CurveTo(Point::new(5.0, 19.104569), Point::new(5.895431, 20.0), Point::new(7.0, 20.0)),
        PathEl::MoveTo(Point::new(17.0, 4.0)),
        PathEl::CurveTo(Point::new(18.104569, 4.0), Point::new(19.0, 4.895431), Point::new(19.0, 6.0)),
        PathEl::LineTo(Point::new(19.0, 9.0)),
        PathEl::CurveTo(Point::new(19.0, 10.656854), Point::new(19.895431, 12.0), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(19.895431, 12.0), Point::new(19.0, 13.343146), Point::new(19.0, 15.0)),
        PathEl::LineTo(Point::new(19.0, 18.0)),
        PathEl::CurveTo(Point::new(19.0, 19.104569), Point::new(18.104569, 20.0), Point::new(17.0, 20.0)),
    ],
};

/// Tabler outline `brackets`.
#[rustfmt::skip]
pub const BRACKETS: Icon = Icon {
    name: "brackets",
    els: &[
        PathEl::MoveTo(Point::new(8.0, 4.0)),
        PathEl::LineTo(Point::new(5.0, 4.0)),
        PathEl::LineTo(Point::new(5.0, 20.0)),
        PathEl::LineTo(Point::new(8.0, 20.0)),
        PathEl::MoveTo(Point::new(16.0, 4.0)),
        PathEl::LineTo(Point::new(19.0, 4.0)),
        PathEl::LineTo(Point::new(19.0, 20.0)),
        PathEl::LineTo(Point::new(16.0, 20.0)),
    ],
};

/// Tabler outline `bucket-droplet`.
#[rustfmt::skip]
pub const BUCKET_DROPLET: Icon = Icon {
    name: "bucket-droplet",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 16.0)),
        PathEl::LineTo(Point::new(6.465, 17.638)),
        PathEl::CurveTo(Point::new(7.192968, 18.420592), Point::new(7.17696, 19.637251), Point::new(6.428655, 20.400421)),
        PathEl::CurveTo(Point::new(5.68035, 21.16359), Point::new(4.464241, 21.203522), Point::new(3.667484, 20.491086)),
        PathEl::CurveTo(Point::new(2.870726, 19.77865), Point::new(2.774939, 18.565662), Point::new(3.45, 17.737)),
        PathEl::LineTo(Point::new(5.0, 16.0)),
        PathEl::MoveTo(Point::new(13.737, 9.737)),
        PathEl::CurveTo(Point::new(16.036, 7.437), Point::new(16.967, 4.642), Point::new(15.818, 3.492)),
        PathEl::CurveTo(Point::new(14.668, 2.342), Point::new(11.873, 3.275), Point::new(9.574, 5.574)),
        PathEl::CurveTo(Point::new(7.274, 7.873), Point::new(6.343, 10.669), Point::new(7.492, 11.818)),
        PathEl::CurveTo(Point::new(8.642, 12.968), Point::new(11.438, 12.036), Point::new(13.737, 9.737)),
        PathEl::MoveTo(Point::new(7.492, 11.818)),
        PathEl::CurveTo(Point::new(7.854, 12.18), Point::new(8.26, 12.494), Point::new(8.7, 12.752)),
        PathEl::LineTo(Point::new(15.595, 16.799)),
        PathEl::CurveTo(Point::new(16.673, 17.356), Point::new(17.85, 16.724), Point::new(19.287, 15.287)),
        PathEl::CurveTo(Point::new(20.724, 13.85), Point::new(21.357, 12.673), Point::new(20.799, 11.595)),
        PathEl::CurveTo(Point::new(20.427, 10.877), Point::new(19.079, 8.578), Point::new(16.752, 4.7)),
        PathEl::CurveTo(Point::new(16.493249, 4.25929), Point::new(16.179387, 3.853354), Point::new(15.818, 3.492)),
    ],
};

/// Tabler outline `building-bank`.
#[rustfmt::skip]
pub const BUILDING_BANK: Icon = Icon {
    name: "building-bank",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 21.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
        PathEl::MoveTo(Point::new(3.0, 10.0)),
        PathEl::LineTo(Point::new(21.0, 10.0)),
        PathEl::MoveTo(Point::new(5.0, 6.0)),
        PathEl::LineTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(19.0, 6.0)),
        PathEl::MoveTo(Point::new(4.0, 10.0)),
        PathEl::LineTo(Point::new(4.0, 21.0)),
        PathEl::MoveTo(Point::new(20.0, 10.0)),
        PathEl::LineTo(Point::new(20.0, 21.0)),
        PathEl::MoveTo(Point::new(8.0, 14.0)),
        PathEl::LineTo(Point::new(8.0, 17.0)),
        PathEl::MoveTo(Point::new(12.0, 14.0)),
        PathEl::LineTo(Point::new(12.0, 17.0)),
        PathEl::MoveTo(Point::new(16.0, 14.0)),
        PathEl::LineTo(Point::new(16.0, 17.0)),
    ],
};

/// Tabler outline `building-community`.
#[rustfmt::skip]
pub const BUILDING_COMMUNITY: Icon = Icon {
    name: "building-community",
    els: &[
        PathEl::MoveTo(Point::new(8.0, 9.0)),
        PathEl::LineTo(Point::new(13.0, 14.0)),
        PathEl::LineTo(Point::new(13.0, 21.0)),
        PathEl::LineTo(Point::new(8.0, 21.0)),
        PathEl::LineTo(Point::new(8.0, 17.0)),
        PathEl::MoveTo(Point::new(8.0, 21.0)),
        PathEl::LineTo(Point::new(3.0, 21.0)),
        PathEl::LineTo(Point::new(3.0, 14.0)),
        PathEl::LineTo(Point::new(8.0, 9.0)),
        PathEl::MoveTo(Point::new(9.0, 10.0)),
        PathEl::LineTo(Point::new(9.0, 4.0)),
        PathEl::CurveTo(Point::new(9.0, 3.447715), Point::new(9.447715, 3.0), Point::new(10.0, 3.0)),
        PathEl::LineTo(Point::new(20.0, 3.0)),
        PathEl::CurveTo(Point::new(20.552285, 3.0), Point::new(21.0, 3.447715), Point::new(21.0, 4.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
        PathEl::LineTo(Point::new(13.0, 21.0)),
        PathEl::MoveTo(Point::new(13.0, 7.0)),
        PathEl::LineTo(Point::new(13.0, 7.01)),
        PathEl::MoveTo(Point::new(17.0, 7.0)),
        PathEl::LineTo(Point::new(17.0, 7.01)),
        PathEl::MoveTo(Point::new(17.0, 11.0)),
        PathEl::LineTo(Point::new(17.0, 11.01)),
        PathEl::MoveTo(Point::new(17.0, 15.0)),
        PathEl::LineTo(Point::new(17.0, 15.01)),
    ],
};

/// Tabler outline `building-factory`.
#[rustfmt::skip]
pub const BUILDING_FACTORY: Icon = Icon {
    name: "building-factory",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 21.0)),
        PathEl::CurveTo(Point::new(5.147, 16.98), Point::new(5.983, 12.973), Point::new(6.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 9.0)),
        PathEl::CurveTo(Point::new(12.017, 12.973), Point::new(12.853, 16.98), Point::new(14.0, 21.0)),
        PathEl::MoveTo(Point::new(12.5, 13.0)),
        PathEl::LineTo(Point::new(17.0, 13.0)),
        PathEl::CurveTo(Point::new(17.025, 15.612), Point::new(17.894, 18.296), Point::new(19.0, 21.0)),
        PathEl::MoveTo(Point::new(9.0, 5.0)),
        PathEl::CurveTo(Point::new(9.461176, 4.357492), Point::new(10.209288, 3.983436), Point::new(11.0, 4.0)),
        PathEl::CurveTo(Point::new(11.790712, 3.983436), Point::new(12.538824, 4.357492), Point::new(13.0, 5.0)),
        PathEl::CurveTo(Point::new(13.461176, 5.642508), Point::new(14.209288, 6.016564), Point::new(15.0, 6.0)),
        PathEl::CurveTo(Point::new(15.790712, 6.016564), Point::new(16.538824, 5.642508), Point::new(17.0, 5.0)),
        PathEl::CurveTo(Point::new(17.461176, 4.357492), Point::new(18.209288, 3.983436), Point::new(19.0, 4.0)),
        PathEl::CurveTo(Point::new(19.790712, 3.983436), Point::new(20.538824, 4.357492), Point::new(21.0, 5.0)),
        PathEl::MoveTo(Point::new(3.0, 21.0)),
        PathEl::LineTo(Point::new(22.0, 21.0)),
    ],
};

/// Tabler outline `calendar`.
#[rustfmt::skip]
pub const CALENDAR: Icon = Icon {
    name: "calendar",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 7.0)),
        PathEl::CurveTo(Point::new(4.0, 5.895431), Point::new(4.895431, 5.0), Point::new(6.0, 5.0)),
        PathEl::LineTo(Point::new(18.0, 5.0)),
        PathEl::CurveTo(Point::new(19.104569, 5.0), Point::new(20.0, 5.895431), Point::new(20.0, 7.0)),
        PathEl::LineTo(Point::new(20.0, 19.0)),
        PathEl::CurveTo(Point::new(20.0, 20.104569), Point::new(19.104569, 21.0), Point::new(18.0, 21.0)),
        PathEl::LineTo(Point::new(6.0, 21.0)),
        PathEl::CurveTo(Point::new(4.895431, 21.0), Point::new(4.0, 20.104569), Point::new(4.0, 19.0)),
        PathEl::LineTo(Point::new(4.0, 7.0)),
        PathEl::MoveTo(Point::new(16.0, 3.0)),
        PathEl::LineTo(Point::new(16.0, 7.0)),
        PathEl::MoveTo(Point::new(8.0, 3.0)),
        PathEl::LineTo(Point::new(8.0, 7.0)),
        PathEl::MoveTo(Point::new(4.0, 11.0)),
        PathEl::LineTo(Point::new(20.0, 11.0)),
        PathEl::MoveTo(Point::new(11.0, 15.0)),
        PathEl::LineTo(Point::new(12.0, 15.0)),
        PathEl::MoveTo(Point::new(12.0, 15.0)),
        PathEl::LineTo(Point::new(12.0, 18.0)),
    ],
};

/// Tabler outline `calendar-event`.
#[rustfmt::skip]
pub const CALENDAR_EVENT: Icon = Icon {
    name: "calendar-event",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 7.0)),
        PathEl::CurveTo(Point::new(4.0, 5.895431), Point::new(4.895431, 5.0), Point::new(6.0, 5.0)),
        PathEl::LineTo(Point::new(18.0, 5.0)),
        PathEl::CurveTo(Point::new(19.104569, 5.0), Point::new(20.0, 5.895431), Point::new(20.0, 7.0)),
        PathEl::LineTo(Point::new(20.0, 19.0)),
        PathEl::CurveTo(Point::new(20.0, 20.104569), Point::new(19.104569, 21.0), Point::new(18.0, 21.0)),
        PathEl::LineTo(Point::new(6.0, 21.0)),
        PathEl::CurveTo(Point::new(4.895431, 21.0), Point::new(4.0, 20.104569), Point::new(4.0, 19.0)),
        PathEl::LineTo(Point::new(4.0, 7.0)),
        PathEl::MoveTo(Point::new(16.0, 3.0)),
        PathEl::LineTo(Point::new(16.0, 7.0)),
        PathEl::MoveTo(Point::new(8.0, 3.0)),
        PathEl::LineTo(Point::new(8.0, 7.0)),
        PathEl::MoveTo(Point::new(4.0, 11.0)),
        PathEl::LineTo(Point::new(20.0, 11.0)),
        PathEl::MoveTo(Point::new(8.0, 15.0)),
        PathEl::LineTo(Point::new(10.0, 15.0)),
        PathEl::LineTo(Point::new(10.0, 17.0)),
        PathEl::LineTo(Point::new(8.0, 17.0)),
        PathEl::LineTo(Point::new(8.0, 15.0)),
    ],
};

/// Tabler outline `calendar-stats`.
#[rustfmt::skip]
pub const CALENDAR_STATS: Icon = Icon {
    name: "calendar-stats",
    els: &[
        PathEl::MoveTo(Point::new(11.795, 21.0)),
        PathEl::LineTo(Point::new(5.0, 21.0)),
        PathEl::CurveTo(Point::new(3.895431, 21.0), Point::new(3.0, 20.104569), Point::new(3.0, 19.0)),
        PathEl::LineTo(Point::new(3.0, 7.0)),
        PathEl::CurveTo(Point::new(3.0, 5.895431), Point::new(3.895431, 5.0), Point::new(5.0, 5.0)),
        PathEl::LineTo(Point::new(17.0, 5.0)),
        PathEl::CurveTo(Point::new(18.104569, 5.0), Point::new(19.0, 5.895431), Point::new(19.0, 7.0)),
        PathEl::LineTo(Point::new(19.0, 11.0)),
        PathEl::MoveTo(Point::new(18.0, 14.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
        PathEl::LineTo(Point::new(22.0, 18.0)),
        PathEl::MoveTo(Point::new(14.0, 18.0)),
        PathEl::CurveTo(Point::new(14.0, 20.209139), Point::new(15.790861, 22.0), Point::new(18.0, 22.0)),
        PathEl::CurveTo(Point::new(20.209139, 22.0), Point::new(22.0, 20.209139), Point::new(22.0, 18.0)),
        PathEl::CurveTo(Point::new(22.0, 15.790861), Point::new(20.209139, 14.0), Point::new(18.0, 14.0)),
        PathEl::CurveTo(Point::new(15.790861, 14.0), Point::new(14.0, 15.790861), Point::new(14.0, 18.0)),
        PathEl::MoveTo(Point::new(15.0, 3.0)),
        PathEl::LineTo(Point::new(15.0, 7.0)),
        PathEl::MoveTo(Point::new(7.0, 3.0)),
        PathEl::LineTo(Point::new(7.0, 7.0)),
        PathEl::MoveTo(Point::new(3.0, 11.0)),
        PathEl::LineTo(Point::new(19.0, 11.0)),
    ],
};

/// Tabler outline `cash`.
#[rustfmt::skip]
pub const CASH: Icon = Icon {
    name: "cash",
    els: &[
        PathEl::MoveTo(Point::new(7.0, 15.0)),
        PathEl::LineTo(Point::new(4.0, 15.0)),
        PathEl::CurveTo(Point::new(3.447715, 15.0), Point::new(3.0, 14.552285), Point::new(3.0, 14.0)),
        PathEl::LineTo(Point::new(3.0, 6.0)),
        PathEl::CurveTo(Point::new(3.0, 5.447715), Point::new(3.447715, 5.0), Point::new(4.0, 5.0)),
        PathEl::LineTo(Point::new(16.0, 5.0)),
        PathEl::CurveTo(Point::new(16.552285, 5.0), Point::new(17.0, 5.447715), Point::new(17.0, 6.0)),
        PathEl::LineTo(Point::new(17.0, 9.0)),
        PathEl::MoveTo(Point::new(7.0, 10.0)),
        PathEl::CurveTo(Point::new(7.0, 9.447715), Point::new(7.447715, 9.0), Point::new(8.0, 9.0)),
        PathEl::LineTo(Point::new(20.0, 9.0)),
        PathEl::CurveTo(Point::new(20.552285, 9.0), Point::new(21.0, 9.447715), Point::new(21.0, 10.0)),
        PathEl::LineTo(Point::new(21.0, 18.0)),
        PathEl::CurveTo(Point::new(21.0, 18.552285), Point::new(20.552285, 19.0), Point::new(20.0, 19.0)),
        PathEl::LineTo(Point::new(8.0, 19.0)),
        PathEl::CurveTo(Point::new(7.447715, 19.0), Point::new(7.0, 18.552285), Point::new(7.0, 18.0)),
        PathEl::LineTo(Point::new(7.0, 10.0)),
        PathEl::MoveTo(Point::new(12.0, 14.0)),
        PathEl::CurveTo(Point::new(12.0, 15.104569), Point::new(12.895431, 16.0), Point::new(14.0, 16.0)),
        PathEl::CurveTo(Point::new(15.104569, 16.0), Point::new(16.0, 15.104569), Point::new(16.0, 14.0)),
        PathEl::CurveTo(Point::new(16.0, 12.895431), Point::new(15.104569, 12.0), Point::new(14.0, 12.0)),
        PathEl::CurveTo(Point::new(12.895431, 12.0), Point::new(12.0, 12.895431), Point::new(12.0, 14.0)),
    ],
};

/// Tabler outline `chart-area`.
#[rustfmt::skip]
pub const CHART_AREA: Icon = Icon {
    name: "chart-area",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 19.0)),
        PathEl::LineTo(Point::new(20.0, 19.0)),
        PathEl::MoveTo(Point::new(4.0, 15.0)),
        PathEl::LineTo(Point::new(8.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 11.0)),
        PathEl::LineTo(Point::new(16.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
        PathEl::LineTo(Point::new(20.0, 15.0)),
        PathEl::LineTo(Point::new(4.0, 15.0)),
    ],
};

/// Tabler outline `chart-bar`.
#[rustfmt::skip]
pub const CHART_BAR: Icon = Icon {
    name: "chart-bar",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 13.0)),
        PathEl::CurveTo(Point::new(3.0, 12.447715), Point::new(3.447715, 12.0), Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(8.0, 12.0)),
        PathEl::CurveTo(Point::new(8.552285, 12.0), Point::new(9.0, 12.447715), Point::new(9.0, 13.0)),
        PathEl::LineTo(Point::new(9.0, 19.0)),
        PathEl::CurveTo(Point::new(9.0, 19.552285), Point::new(8.552285, 20.0), Point::new(8.0, 20.0)),
        PathEl::LineTo(Point::new(4.0, 20.0)),
        PathEl::CurveTo(Point::new(3.447715, 20.0), Point::new(3.0, 19.552285), Point::new(3.0, 19.0)),
        PathEl::LineTo(Point::new(3.0, 13.0)),
        PathEl::MoveTo(Point::new(15.0, 9.0)),
        PathEl::CurveTo(Point::new(15.0, 8.447715), Point::new(15.447715, 8.0), Point::new(16.0, 8.0)),
        PathEl::LineTo(Point::new(20.0, 8.0)),
        PathEl::CurveTo(Point::new(20.552285, 8.0), Point::new(21.0, 8.447715), Point::new(21.0, 9.0)),
        PathEl::LineTo(Point::new(21.0, 19.0)),
        PathEl::CurveTo(Point::new(21.0, 19.552285), Point::new(20.552285, 20.0), Point::new(20.0, 20.0)),
        PathEl::LineTo(Point::new(16.0, 20.0)),
        PathEl::CurveTo(Point::new(15.447715, 20.0), Point::new(15.0, 19.552285), Point::new(15.0, 19.0)),
        PathEl::LineTo(Point::new(15.0, 9.0)),
        PathEl::MoveTo(Point::new(9.0, 5.0)),
        PathEl::CurveTo(Point::new(9.0, 4.447715), Point::new(9.447715, 4.0), Point::new(10.0, 4.0)),
        PathEl::LineTo(Point::new(14.0, 4.0)),
        PathEl::CurveTo(Point::new(14.552285, 4.0), Point::new(15.0, 4.447715), Point::new(15.0, 5.0)),
        PathEl::LineTo(Point::new(15.0, 19.0)),
        PathEl::CurveTo(Point::new(15.0, 19.552285), Point::new(14.552285, 20.0), Point::new(14.0, 20.0)),
        PathEl::LineTo(Point::new(10.0, 20.0)),
        PathEl::CurveTo(Point::new(9.447715, 20.0), Point::new(9.0, 19.552285), Point::new(9.0, 19.0)),
        PathEl::LineTo(Point::new(9.0, 5.0)),
        PathEl::MoveTo(Point::new(4.0, 20.0)),
        PathEl::LineTo(Point::new(18.0, 20.0)),
    ],
};

/// Tabler outline `chart-candle`.
#[rustfmt::skip]
pub const CHART_CANDLE: Icon = Icon {
    name: "chart-candle",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 7.0)),
        PathEl::CurveTo(Point::new(4.0, 6.447715), Point::new(4.447715, 6.0), Point::new(5.0, 6.0)),
        PathEl::LineTo(Point::new(7.0, 6.0)),
        PathEl::CurveTo(Point::new(7.552285, 6.0), Point::new(8.0, 6.447715), Point::new(8.0, 7.0)),
        PathEl::LineTo(Point::new(8.0, 10.0)),
        PathEl::CurveTo(Point::new(8.0, 10.552285), Point::new(7.552285, 11.0), Point::new(7.0, 11.0)),
        PathEl::LineTo(Point::new(5.0, 11.0)),
        PathEl::CurveTo(Point::new(4.447715, 11.0), Point::new(4.0, 10.552285), Point::new(4.0, 10.0)),
        PathEl::LineTo(Point::new(4.0, 7.0)),
        PathEl::MoveTo(Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(6.0, 6.0)),
        PathEl::MoveTo(Point::new(6.0, 11.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::MoveTo(Point::new(10.0, 15.0)),
        PathEl::CurveTo(Point::new(10.0, 14.447715), Point::new(10.447715, 14.0), Point::new(11.0, 14.0)),
        PathEl::LineTo(Point::new(13.0, 14.0)),
        PathEl::CurveTo(Point::new(13.552285, 14.0), Point::new(14.0, 14.447715), Point::new(14.0, 15.0)),
        PathEl::LineTo(Point::new(14.0, 18.0)),
        PathEl::CurveTo(Point::new(14.0, 18.552285), Point::new(13.552285, 19.0), Point::new(13.0, 19.0)),
        PathEl::LineTo(Point::new(11.0, 19.0)),
        PathEl::CurveTo(Point::new(10.447715, 19.0), Point::new(10.0, 18.552285), Point::new(10.0, 18.0)),
        PathEl::LineTo(Point::new(10.0, 15.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 14.0)),
        PathEl::MoveTo(Point::new(12.0, 19.0)),
        PathEl::LineTo(Point::new(12.0, 20.0)),
        PathEl::MoveTo(Point::new(16.0, 6.0)),
        PathEl::CurveTo(Point::new(16.0, 5.447715), Point::new(16.447715, 5.0), Point::new(17.0, 5.0)),
        PathEl::LineTo(Point::new(19.0, 5.0)),
        PathEl::CurveTo(Point::new(19.552285, 5.0), Point::new(20.0, 5.447715), Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
        PathEl::CurveTo(Point::new(20.0, 10.552285), Point::new(19.552285, 11.0), Point::new(19.0, 11.0)),
        PathEl::LineTo(Point::new(17.0, 11.0)),
        PathEl::CurveTo(Point::new(16.447715, 11.0), Point::new(16.0, 10.552285), Point::new(16.0, 10.0)),
        PathEl::LineTo(Point::new(16.0, 6.0)),
        PathEl::MoveTo(Point::new(18.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 5.0)),
        PathEl::MoveTo(Point::new(18.0, 11.0)),
        PathEl::LineTo(Point::new(18.0, 20.0)),
    ],
};

/// Tabler outline `chart-dots`.
#[rustfmt::skip]
pub const CHART_DOTS: Icon = Icon {
    name: "chart-dots",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 3.0)),
        PathEl::LineTo(Point::new(3.0, 21.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
        PathEl::MoveTo(Point::new(7.0, 9.0)),
        PathEl::CurveTo(Point::new(7.0, 10.104569), Point::new(7.895431, 11.0), Point::new(9.0, 11.0)),
        PathEl::CurveTo(Point::new(10.104569, 11.0), Point::new(11.0, 10.104569), Point::new(11.0, 9.0)),
        PathEl::CurveTo(Point::new(11.0, 7.895431), Point::new(10.104569, 7.0), Point::new(9.0, 7.0)),
        PathEl::CurveTo(Point::new(7.895431, 7.0), Point::new(7.0, 7.895431), Point::new(7.0, 9.0)),
        PathEl::MoveTo(Point::new(17.0, 7.0)),
        PathEl::CurveTo(Point::new(17.0, 8.104569), Point::new(17.895431, 9.0), Point::new(19.0, 9.0)),
        PathEl::CurveTo(Point::new(20.104569, 9.0), Point::new(21.0, 8.104569), Point::new(21.0, 7.0)),
        PathEl::CurveTo(Point::new(21.0, 5.895431), Point::new(20.104569, 5.0), Point::new(19.0, 5.0)),
        PathEl::CurveTo(Point::new(17.895431, 5.0), Point::new(17.0, 5.895431), Point::new(17.0, 7.0)),
        PathEl::MoveTo(Point::new(12.0, 15.0)),
        PathEl::CurveTo(Point::new(12.0, 16.104569), Point::new(12.895431, 17.0), Point::new(14.0, 17.0)),
        PathEl::CurveTo(Point::new(15.104569, 17.0), Point::new(16.0, 16.104569), Point::new(16.0, 15.0)),
        PathEl::CurveTo(Point::new(16.0, 13.895431), Point::new(15.104569, 13.0), Point::new(14.0, 13.0)),
        PathEl::CurveTo(Point::new(12.895431, 13.0), Point::new(12.0, 13.895431), Point::new(12.0, 15.0)),
        PathEl::MoveTo(Point::new(10.16, 10.62)),
        PathEl::LineTo(Point::new(12.5, 13.5)),
        PathEl::MoveTo(Point::new(15.088, 13.328)),
        PathEl::LineTo(Point::new(17.925, 8.742)),
    ],
};

/// Tabler outline `chart-funnel`.
#[rustfmt::skip]
pub const CHART_FUNNEL: Icon = Icon {
    name: "chart-funnel",
    els: &[
        PathEl::MoveTo(Point::new(4.387, 3.0)),
        PathEl::LineTo(Point::new(19.613, 3.0)),
        PathEl::CurveTo(Point::new(19.934267, 3.000244), Point::new(20.235854, 3.154826), Point::new(20.423635, 3.4155)),
        PathEl::CurveTo(Point::new(20.611416, 3.676174), Point::new(20.662521, 4.011195), Point::new(20.561, 4.316)),
        PathEl::LineTo(Point::new(15.456, 19.632)),
        PathEl::CurveTo(Point::new(15.183856, 20.449086), Point::new(14.419215, 21.000207), Point::new(13.558, 21.0)),
        PathEl::LineTo(Point::new(10.442, 21.0)),
        PathEl::CurveTo(Point::new(9.580785, 21.000207), Point::new(8.816144, 20.449086), Point::new(8.544, 19.632)),
        PathEl::LineTo(Point::new(3.44, 4.316)),
        PathEl::CurveTo(Point::new(3.338535, 4.011362), Point::new(3.389525, 3.67653), Point::new(3.577072, 3.415905)),
        PathEl::CurveTo(Point::new(3.76462, 3.15528), Point::new(4.065909, 3.000565), Point::new(4.387, 3.0)),
        PathEl::MoveTo(Point::new(5.0, 9.0)),
        PathEl::LineTo(Point::new(19.0, 9.0)),
        PathEl::MoveTo(Point::new(7.0, 15.0)),
        PathEl::LineTo(Point::new(17.0, 15.0)),
    ],
};

/// Tabler outline `chart-histogram`.
#[rustfmt::skip]
pub const CHART_HISTOGRAM: Icon = Icon {
    name: "chart-histogram",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 3.0)),
        PathEl::LineTo(Point::new(3.0, 21.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
        PathEl::MoveTo(Point::new(20.0, 18.0)),
        PathEl::LineTo(Point::new(20.0, 21.0)),
        PathEl::MoveTo(Point::new(16.0, 16.0)),
        PathEl::LineTo(Point::new(16.0, 21.0)),
        PathEl::MoveTo(Point::new(12.0, 13.0)),
        PathEl::LineTo(Point::new(12.0, 21.0)),
        PathEl::MoveTo(Point::new(8.0, 16.0)),
        PathEl::LineTo(Point::new(8.0, 21.0)),
        PathEl::MoveTo(Point::new(3.0, 11.0)),
        PathEl::CurveTo(Point::new(9.0, 11.0), Point::new(8.0, 6.0), Point::new(12.0, 6.0)),
        PathEl::CurveTo(Point::new(16.0, 6.0), Point::new(15.0, 11.0), Point::new(21.0, 11.0)),
    ],
};

/// Tabler outline `chart-line`.
#[rustfmt::skip]
pub const CHART_LINE: Icon = Icon {
    name: "chart-line",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 19.0)),
        PathEl::LineTo(Point::new(20.0, 19.0)),
        PathEl::MoveTo(Point::new(4.0, 15.0)),
        PathEl::LineTo(Point::new(8.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 11.0)),
        PathEl::LineTo(Point::new(16.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
    ],
};

/// Tabler outline `chart-pie`.
#[rustfmt::skip]
pub const CHART_PIE: Icon = Icon {
    name: "chart-pie",
    els: &[
        PathEl::MoveTo(Point::new(10.0, 3.2)),
        PathEl::CurveTo(Point::new(5.670017, 4.203791), Point::new(2.721258, 8.21823), Point::new(3.058442, 12.650233)),
        PathEl::CurveTo(Point::new(3.395626, 17.082236), Point::new(6.917764, 20.604374), Point::new(11.349767, 20.941558)),
        PathEl::CurveTo(Point::new(15.78177, 21.278742), Point::new(19.796209, 18.329983), Point::new(20.8, 14.0)),
        PathEl::CurveTo(Point::new(20.8, 13.447715), Point::new(20.352285, 13.0), Point::new(19.8, 13.0)),
        PathEl::LineTo(Point::new(13.0, 13.0)),
        PathEl::CurveTo(Point::new(11.895431, 13.0), Point::new(11.0, 12.104569), Point::new(11.0, 11.0)),
        PathEl::LineTo(Point::new(11.0, 4.0)),
        PathEl::CurveTo(Point::new(10.974905, 3.760692), Point::new(10.855027, 3.541397), Point::new(10.667134, 3.391083)),
        PathEl::CurveTo(Point::new(10.479241, 3.240768), Point::new(10.23898, 3.171952), Point::new(10.0, 3.2)),
        PathEl::MoveTo(Point::new(15.0, 3.5)),
        PathEl::CurveTo(Point::new(17.571806, 4.405563), Point::new(19.594437, 6.428194), Point::new(20.5, 9.0)),
        PathEl::LineTo(Point::new(16.0, 9.0)),
        PathEl::CurveTo(Point::new(15.447715, 9.0), Point::new(15.0, 8.552285), Point::new(15.0, 8.0)),
        PathEl::LineTo(Point::new(15.0, 3.5)),
    ],
};

/// Tabler outline `chart-radar`.
#[rustfmt::skip]
pub const CHART_RADAR: Icon = Icon {
    name: "chart-radar",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(21.5, 10.0)),
        PathEl::LineTo(Point::new(18.0, 21.0)),
        PathEl::LineTo(Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(2.5, 10.0)),
        PathEl::LineTo(Point::new(12.0, 3.0)),
        PathEl::MoveTo(Point::new(12.0, 7.5)),
        PathEl::LineTo(Point::new(17.5, 11.5)),
        PathEl::LineTo(Point::new(15.0, 17.0)),
        PathEl::LineTo(Point::new(8.5, 17.0)),
        PathEl::LineTo(Point::new(6.5, 11.5)),
        PathEl::LineTo(Point::new(12.0, 7.5)),
        PathEl::MoveTo(Point::new(2.5, 10.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::LineTo(Point::new(21.5, 10.0)),
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::LineTo(Point::new(18.0, 21.0)),
        PathEl::MoveTo(Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
    ],
};

/// Tabler outline `chart-sankey`.
#[rustfmt::skip]
pub const CHART_SANKEY: Icon = Icon {
    name: "chart-sankey",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(10.944, 6.0), Point::new(13.056, 14.0), Point::new(20.0, 14.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::CurveTo(Point::new(10.37, 12.0), Point::new(13.63, 18.0), Point::new(20.0, 18.0)),
        PathEl::MoveTo(Point::new(20.0, 6.0)),
        PathEl::CurveTo(Point::new(12.474, 6.0), Point::new(12.095, 18.0), Point::new(4.0, 18.0)),
    ],
};

/// Tabler outline `chart-treemap`.
#[rustfmt::skip]
pub const CHART_TREEMAP: Icon = Icon {
    name: "chart-treemap",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 4.895431), Point::new(4.895431, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(19.104569, 4.0), Point::new(20.0, 4.895431), Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 18.0)),
        PathEl::CurveTo(Point::new(20.0, 19.104569), Point::new(19.104569, 20.0), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(4.895431, 20.0), Point::new(4.0, 19.104569), Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 20.0)),
        PathEl::MoveTo(Point::new(4.0, 15.0)),
        PathEl::LineTo(Point::new(12.0, 15.0)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
        PathEl::MoveTo(Point::new(16.0, 12.0)),
        PathEl::LineTo(Point::new(16.0, 20.0)),
        PathEl::MoveTo(Point::new(16.0, 16.0)),
        PathEl::LineTo(Point::new(20.0, 16.0)),
    ],
};

/// Tabler outline `check`.
#[rustfmt::skip]
pub const CHECK: Icon = Icon {
    name: "check",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 12.0)),
        PathEl::LineTo(Point::new(10.0, 17.0)),
        PathEl::LineTo(Point::new(20.0, 7.0)),
    ],
};

/// Tabler outline `checkbox`.
#[rustfmt::skip]
pub const CHECKBOX: Icon = Icon {
    name: "checkbox",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 11.0)),
        PathEl::LineTo(Point::new(12.0, 14.0)),
        PathEl::LineTo(Point::new(20.0, 6.0)),
        PathEl::MoveTo(Point::new(20.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 18.0)),
        PathEl::CurveTo(Point::new(20.0, 19.104569), Point::new(19.104569, 20.0), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(4.895431, 20.0), Point::new(4.0, 19.104569), Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 4.895431), Point::new(4.895431, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(15.0, 4.0)),
    ],
};

/// Tabler outline `chevron-down`.
#[rustfmt::skip]
pub const CHEVRON_DOWN: Icon = Icon {
    name: "chevron-down",
    els: &[
        PathEl::MoveTo(Point::new(6.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 15.0)),
        PathEl::LineTo(Point::new(18.0, 9.0)),
    ],
};

/// Tabler outline `chevron-left`.
#[rustfmt::skip]
pub const CHEVRON_LEFT: Icon = Icon {
    name: "chevron-left",
    els: &[
        PathEl::MoveTo(Point::new(15.0, 6.0)),
        PathEl::LineTo(Point::new(9.0, 12.0)),
        PathEl::LineTo(Point::new(15.0, 18.0)),
    ],
};

/// Tabler outline `chevron-right`.
#[rustfmt::skip]
pub const CHEVRON_RIGHT: Icon = Icon {
    name: "chevron-right",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 6.0)),
        PathEl::LineTo(Point::new(15.0, 12.0)),
        PathEl::LineTo(Point::new(9.0, 18.0)),
    ],
};

/// Tabler outline `chevron-up`.
#[rustfmt::skip]
pub const CHEVRON_UP: Icon = Icon {
    name: "chevron-up",
    els: &[
        PathEl::MoveTo(Point::new(6.0, 15.0)),
        PathEl::LineTo(Point::new(12.0, 9.0)),
        PathEl::LineTo(Point::new(18.0, 15.0)),
    ],
};

/// Tabler outline `circle-check`.
#[rustfmt::skip]
pub const CIRCLE_CHECK: Icon = Icon {
    name: "circle-check",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 12.0)),
        PathEl::LineTo(Point::new(11.0, 14.0)),
        PathEl::LineTo(Point::new(15.0, 10.0)),
    ],
};

/// Tabler outline `circle-x`.
#[rustfmt::skip]
pub const CIRCLE_X: Icon = Icon {
    name: "circle-x",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(10.0, 10.0)),
        PathEl::LineTo(Point::new(14.0, 14.0)),
        PathEl::MoveTo(Point::new(14.0, 10.0)),
        PathEl::LineTo(Point::new(10.0, 14.0)),
    ],
};

/// Tabler outline `clock`.
#[rustfmt::skip]
pub const CLOCK: Icon = Icon {
    name: "clock",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(15.0, 15.0)),
    ],
};

/// Tabler outline `clock-hour-4`.
#[rustfmt::skip]
pub const CLOCK_HOUR_4: Icon = Icon {
    name: "clock-hour-4",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(15.0, 14.0)),
        PathEl::MoveTo(Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 12.0)),
    ],
};

/// Tabler outline `cloud`.
#[rustfmt::skip]
pub const CLOUD: Icon = Icon {
    name: "cloud",
    els: &[
        PathEl::MoveTo(Point::new(6.657, 18.0)),
        PathEl::CurveTo(Point::new(4.085, 18.0), Point::new(2.0, 15.993), Point::new(2.0, 13.517)),
        PathEl::CurveTo(Point::new(2.0, 11.042), Point::new(4.085, 9.035), Point::new(6.657, 9.035)),
        PathEl::CurveTo(Point::new(7.05, 7.273), Point::new(8.451, 5.835), Point::new(10.332, 5.262)),
        PathEl::CurveTo(Point::new(12.212, 4.69), Point::new(14.288, 5.069), Point::new(15.776, 6.262)),
        PathEl::CurveTo(Point::new(17.264, 7.452), Point::new(17.938, 9.269), Point::new(17.546, 11.031)),
        PathEl::LineTo(Point::new(18.536, 11.031)),
        PathEl::CurveTo(Point::new(20.449, 11.031), Point::new(22.0, 12.591), Point::new(22.0, 14.517)),
        PathEl::CurveTo(Point::new(22.0, 16.444), Point::new(20.449, 18.004), Point::new(18.535, 18.004)),
        PathEl::LineTo(Point::new(6.657, 18.004)),
    ],
};

/// Tabler outline `code`.
#[rustfmt::skip]
pub const CODE: Icon = Icon {
    name: "code",
    els: &[
        PathEl::MoveTo(Point::new(7.0, 8.0)),
        PathEl::LineTo(Point::new(3.0, 12.0)),
        PathEl::LineTo(Point::new(7.0, 16.0)),
        PathEl::MoveTo(Point::new(17.0, 8.0)),
        PathEl::LineTo(Point::new(21.0, 12.0)),
        PathEl::LineTo(Point::new(17.0, 16.0)),
        PathEl::MoveTo(Point::new(14.0, 4.0)),
        PathEl::LineTo(Point::new(10.0, 20.0)),
    ],
};

/// Tabler outline `code-dots`.
#[rustfmt::skip]
pub const CODE_DOTS: Icon = Icon {
    name: "code-dots",
    els: &[
        PathEl::MoveTo(Point::new(15.0, 12.0)),
        PathEl::LineTo(Point::new(15.01, 12.0)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(12.01, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 12.0)),
        PathEl::LineTo(Point::new(9.01, 12.0)),
        PathEl::MoveTo(Point::new(6.0, 19.0)),
        PathEl::CurveTo(Point::new(4.895431, 19.0), Point::new(4.0, 18.104569), Point::new(4.0, 17.0)),
        PathEl::LineTo(Point::new(4.0, 13.0)),
        PathEl::LineTo(Point::new(3.0, 12.0)),
        PathEl::LineTo(Point::new(4.0, 11.0)),
        PathEl::LineTo(Point::new(4.0, 7.0)),
        PathEl::CurveTo(Point::new(4.0, 5.895431), Point::new(4.895431, 5.0), Point::new(6.0, 5.0)),
        PathEl::MoveTo(Point::new(18.0, 19.0)),
        PathEl::CurveTo(Point::new(19.104569, 19.0), Point::new(20.0, 18.104569), Point::new(20.0, 17.0)),
        PathEl::LineTo(Point::new(20.0, 13.0)),
        PathEl::LineTo(Point::new(21.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 11.0)),
        PathEl::LineTo(Point::new(20.0, 7.0)),
        PathEl::CurveTo(Point::new(20.0, 5.895431), Point::new(19.104569, 5.0), Point::new(18.0, 5.0)),
    ],
};

/// Tabler outline `coin`.
#[rustfmt::skip]
pub const COIN: Icon = Icon {
    name: "coin",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(14.8, 9.0)),
        PathEl::CurveTo(Point::new(14.430867, 8.359677), Point::new(13.738684, 7.975131), Point::new(13.0, 8.0)),
        PathEl::LineTo(Point::new(11.0, 8.0)),
        PathEl::CurveTo(Point::new(9.895431, 8.0), Point::new(9.0, 8.895431), Point::new(9.0, 10.0)),
        PathEl::CurveTo(Point::new(9.0, 11.104569), Point::new(9.895431, 12.0), Point::new(11.0, 12.0)),
        PathEl::LineTo(Point::new(13.0, 12.0)),
        PathEl::CurveTo(Point::new(14.104569, 12.0), Point::new(15.0, 12.895431), Point::new(15.0, 14.0)),
        PathEl::CurveTo(Point::new(15.0, 15.104569), Point::new(14.104569, 16.0), Point::new(13.0, 16.0)),
        PathEl::LineTo(Point::new(11.0, 16.0)),
        PathEl::CurveTo(Point::new(10.261316, 16.024869), Point::new(9.569133, 15.640323), Point::new(9.2, 15.0)),
        PathEl::MoveTo(Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 17.0)),
    ],
};

/// Tabler outline `copy`.
#[rustfmt::skip]
pub const COPY: Icon = Icon {
    name: "copy",
    els: &[
        PathEl::MoveTo(Point::new(7.0, 9.667)),
        PathEl::CurveTo(Point::new(7.0, 8.194057), Point::new(8.194057, 7.0), Point::new(9.667, 7.0)),
        PathEl::LineTo(Point::new(18.333, 7.0)),
        PathEl::CurveTo(Point::new(19.805943, 7.0), Point::new(21.0, 8.194057), Point::new(21.0, 9.667)),
        PathEl::LineTo(Point::new(21.0, 18.333)),
        PathEl::CurveTo(Point::new(21.0, 19.805943), Point::new(19.805943, 21.0), Point::new(18.333, 21.0)),
        PathEl::LineTo(Point::new(9.667, 21.0)),
        PathEl::CurveTo(Point::new(8.194057, 21.0), Point::new(7.0, 19.805943), Point::new(7.0, 18.333)),
        PathEl::LineTo(Point::new(7.0, 9.667)),
        PathEl::MoveTo(Point::new(4.012, 16.737)),
        PathEl::CurveTo(Point::new(3.387801, 16.381153), Point::new(3.001732, 15.718504), Point::new(3.0, 15.0)),
        PathEl::LineTo(Point::new(3.0, 5.0)),
        PathEl::CurveTo(Point::new(3.0, 3.9), Point::new(3.9, 3.0), Point::new(5.0, 3.0)),
        PathEl::LineTo(Point::new(15.0, 3.0)),
        PathEl::CurveTo(Point::new(15.75, 3.0), Point::new(16.158, 3.385), Point::new(16.5, 4.0)),
    ],
};

/// Tabler outline `copy-off`.
#[rustfmt::skip]
pub const COPY_OFF: Icon = Icon {
    name: "copy-off",
    els: &[
        PathEl::MoveTo(Point::new(19.414, 19.415)),
        PathEl::CurveTo(Point::new(19.038851, 19.789732), Point::new(18.530246, 20.000152), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(10.0, 20.0)),
        PathEl::CurveTo(Point::new(8.895431, 20.0), Point::new(8.0, 19.104569), Point::new(8.0, 18.0)),
        PathEl::LineTo(Point::new(8.0, 10.0)),
        PathEl::CurveTo(Point::new(8.0, 9.446), Point::new(8.225, 8.945), Point::new(8.589, 8.583)),
        PathEl::MoveTo(Point::new(12.0, 8.0)),
        PathEl::LineTo(Point::new(18.0, 8.0)),
        PathEl::CurveTo(Point::new(19.104569, 8.0), Point::new(20.0, 8.895431), Point::new(20.0, 10.0)),
        PathEl::LineTo(Point::new(20.0, 16.0)),
        PathEl::MoveTo(Point::new(16.0, 8.0)),
        PathEl::LineTo(Point::new(16.0, 6.0)),
        PathEl::CurveTo(Point::new(16.0, 4.895431), Point::new(15.104569, 4.0), Point::new(14.0, 4.0)),
        PathEl::LineTo(Point::new(8.0, 4.0)),
        PathEl::MoveTo(Point::new(4.582, 4.59)),
        PathEl::CurveTo(Point::new(4.222, 4.95), Point::new(4.0, 5.45), Point::new(4.0, 6.0)),
        PathEl::LineTo(Point::new(4.0, 14.0)),
        PathEl::CurveTo(Point::new(4.0, 15.104569), Point::new(4.895431, 16.0), Point::new(6.0, 16.0)),
        PathEl::LineTo(Point::new(8.0, 16.0)),
        PathEl::MoveTo(Point::new(3.0, 3.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
    ],
};

/// Tabler outline `credit-card`.
#[rustfmt::skip]
pub const CREDIT_CARD: Icon = Icon {
    name: "credit-card",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 8.0)),
        PathEl::CurveTo(Point::new(3.0, 6.343146), Point::new(4.343146, 5.0), Point::new(6.0, 5.0)),
        PathEl::LineTo(Point::new(18.0, 5.0)),
        PathEl::CurveTo(Point::new(19.656854, 5.0), Point::new(21.0, 6.343146), Point::new(21.0, 8.0)),
        PathEl::LineTo(Point::new(21.0, 16.0)),
        PathEl::CurveTo(Point::new(21.0, 17.656854), Point::new(19.656854, 19.0), Point::new(18.0, 19.0)),
        PathEl::LineTo(Point::new(6.0, 19.0)),
        PathEl::CurveTo(Point::new(4.343146, 19.0), Point::new(3.0, 17.656854), Point::new(3.0, 16.0)),
        PathEl::LineTo(Point::new(3.0, 8.0)),
        PathEl::MoveTo(Point::new(3.0, 10.0)),
        PathEl::LineTo(Point::new(21.0, 10.0)),
        PathEl::MoveTo(Point::new(7.0, 15.0)),
        PathEl::LineTo(Point::new(7.01, 15.0)),
        PathEl::MoveTo(Point::new(11.0, 15.0)),
        PathEl::LineTo(Point::new(13.0, 15.0)),
    ],
};

/// Tabler outline `currency-bitcoin`.
#[rustfmt::skip]
pub const CURRENCY_BITCOIN: Icon = Icon {
    name: "currency-bitcoin",
    els: &[
        PathEl::MoveTo(Point::new(6.0, 6.0)),
        PathEl::LineTo(Point::new(14.0, 6.0)),
        PathEl::CurveTo(Point::new(15.656854, 6.0), Point::new(17.0, 7.343146), Point::new(17.0, 9.0)),
        PathEl::CurveTo(Point::new(17.0, 10.656854), Point::new(15.656854, 12.0), Point::new(14.0, 12.0)),
        PathEl::CurveTo(Point::new(15.656854, 12.0), Point::new(17.0, 13.343146), Point::new(17.0, 15.0)),
        PathEl::CurveTo(Point::new(17.0, 16.656854), Point::new(15.656854, 18.0), Point::new(14.0, 18.0)),
        PathEl::LineTo(Point::new(6.0, 18.0)),
        PathEl::MoveTo(Point::new(8.0, 6.0)),
        PathEl::LineTo(Point::new(8.0, 18.0)),
        PathEl::MoveTo(Point::new(8.0, 12.0)),
        PathEl::LineTo(Point::new(14.0, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 3.0)),
        PathEl::LineTo(Point::new(9.0, 6.0)),
        PathEl::MoveTo(Point::new(13.0, 3.0)),
        PathEl::LineTo(Point::new(13.0, 6.0)),
        PathEl::MoveTo(Point::new(9.0, 18.0)),
        PathEl::LineTo(Point::new(9.0, 21.0)),
        PathEl::MoveTo(Point::new(13.0, 18.0)),
        PathEl::LineTo(Point::new(13.0, 21.0)),
    ],
};

/// Tabler outline `current-location`.
#[rustfmt::skip]
pub const CURRENT_LOCATION: Icon = Icon {
    name: "current-location",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 12.0)),
        PathEl::CurveTo(Point::new(9.0, 13.656854), Point::new(10.343146, 15.0), Point::new(12.0, 15.0)),
        PathEl::CurveTo(Point::new(13.656854, 15.0), Point::new(15.0, 13.656854), Point::new(15.0, 12.0)),
        PathEl::CurveTo(Point::new(15.0, 10.343146), Point::new(13.656854, 9.0), Point::new(12.0, 9.0)),
        PathEl::CurveTo(Point::new(10.343146, 9.0), Point::new(9.0, 10.343146), Point::new(9.0, 12.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::CurveTo(Point::new(4.0, 16.418278), Point::new(7.581722, 20.0), Point::new(12.0, 20.0)),
        PathEl::CurveTo(Point::new(16.418278, 20.0), Point::new(20.0, 16.418278), Point::new(20.0, 12.0)),
        PathEl::CurveTo(Point::new(20.0, 7.581722), Point::new(16.418278, 4.0), Point::new(12.0, 4.0)),
        PathEl::CurveTo(Point::new(7.581722, 4.0), Point::new(4.0, 7.581722), Point::new(4.0, 12.0)),
        PathEl::MoveTo(Point::new(12.0, 2.0)),
        PathEl::LineTo(Point::new(12.0, 4.0)),
        PathEl::MoveTo(Point::new(12.0, 20.0)),
        PathEl::LineTo(Point::new(12.0, 22.0)),
        PathEl::MoveTo(Point::new(20.0, 12.0)),
        PathEl::LineTo(Point::new(22.0, 12.0)),
        PathEl::MoveTo(Point::new(2.0, 12.0)),
        PathEl::LineTo(Point::new(4.0, 12.0)),
    ],
};

/// Tabler outline `cursor-text`.
#[rustfmt::skip]
pub const CURSOR_TEXT: Icon = Icon {
    name: "cursor-text",
    els: &[
        PathEl::MoveTo(Point::new(10.0, 12.0)),
        PathEl::LineTo(Point::new(14.0, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 4.0)),
        PathEl::CurveTo(Point::new(10.656854, 4.0), Point::new(12.0, 5.343146), Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 17.0)),
        PathEl::CurveTo(Point::new(12.0, 18.656854), Point::new(10.656854, 20.0), Point::new(9.0, 20.0)),
        PathEl::MoveTo(Point::new(15.0, 4.0)),
        PathEl::CurveTo(Point::new(13.343146, 4.0), Point::new(12.0, 5.343146), Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 17.0)),
        PathEl::CurveTo(Point::new(12.0, 18.656854), Point::new(13.343146, 20.0), Point::new(15.0, 20.0)),
    ],
};

/// Tabler outline `database`.
#[rustfmt::skip]
pub const DATABASE: Icon = Icon {
    name: "database",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 7.656854), Point::new(7.581722, 9.0), Point::new(12.0, 9.0)),
        PathEl::CurveTo(Point::new(16.418278, 9.0), Point::new(20.0, 7.656854), Point::new(20.0, 6.0)),
        PathEl::CurveTo(Point::new(20.0, 4.343146), Point::new(16.418278, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.581722, 3.0), Point::new(4.0, 4.343146), Point::new(4.0, 6.0)),
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::LineTo(Point::new(4.0, 12.0)),
        PathEl::CurveTo(Point::new(4.0, 13.656854), Point::new(7.581722, 15.0), Point::new(12.0, 15.0)),
        PathEl::CurveTo(Point::new(16.418278, 15.0), Point::new(20.0, 13.656854), Point::new(20.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 6.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(4.0, 18.0)),
        PathEl::CurveTo(Point::new(4.0, 19.656854), Point::new(7.581722, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.418278, 21.0), Point::new(20.0, 19.656854), Point::new(20.0, 18.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
    ],
};

/// Tabler outline `dna`.
#[rustfmt::skip]
pub const DNA: Icon = Icon {
    name: "dna",
    els: &[
        PathEl::MoveTo(Point::new(14.828, 14.828)),
        PathEl::CurveTo(Point::new(15.867826, 13.823702), Point::new(16.28485, 12.336488), Point::new(15.918789, 10.937971)),
        PathEl::CurveTo(Point::new(15.552727, 9.539453), Point::new(14.460547, 8.447273), Point::new(13.062029, 8.081211)),
        PathEl::CurveTo(Point::new(11.663512, 7.71515), Point::new(10.176298, 8.132174), Point::new(9.172, 9.172)),
        PathEl::CurveTo(Point::new(7.656111, 10.741516), Point::new(7.677791, 13.236339), Point::new(9.220726, 14.779274)),
        PathEl::CurveTo(Point::new(10.763661, 16.322209), Point::new(13.258484, 16.343889), Point::new(14.828, 14.828)),
        PathEl::MoveTo(Point::new(9.172, 20.485)),
        PathEl::CurveTo(Point::new(10.734137, 18.922863), Point::new(10.734137, 16.390137), Point::new(9.172, 14.828)),
        PathEl::CurveTo(Point::new(7.609863, 13.265863), Point::new(5.077137, 13.265863), Point::new(3.515, 14.828)),
        PathEl::MoveTo(Point::new(14.828, 3.515)),
        PathEl::CurveTo(Point::new(13.265863, 5.077137), Point::new(13.265863, 7.609863), Point::new(14.828, 9.172)),
        PathEl::CurveTo(Point::new(16.390137, 10.734137), Point::new(18.922863, 10.734137), Point::new(20.485, 9.172)),
    ],
};

/// Tabler outline `dots-vertical`.
#[rustfmt::skip]
pub const DOTS_VERTICAL: Icon = Icon {
    name: "dots-vertical",
    els: &[
        PathEl::MoveTo(Point::new(11.0, 12.0)),
        PathEl::CurveTo(Point::new(11.0, 12.552285), Point::new(11.447715, 13.0), Point::new(12.0, 13.0)),
        PathEl::CurveTo(Point::new(12.552285, 13.0), Point::new(13.0, 12.552285), Point::new(13.0, 12.0)),
        PathEl::CurveTo(Point::new(13.0, 11.447715), Point::new(12.552285, 11.0), Point::new(12.0, 11.0)),
        PathEl::CurveTo(Point::new(11.447715, 11.0), Point::new(11.0, 11.447715), Point::new(11.0, 12.0)),
        PathEl::MoveTo(Point::new(11.0, 19.0)),
        PathEl::CurveTo(Point::new(11.0, 19.552285), Point::new(11.447715, 20.0), Point::new(12.0, 20.0)),
        PathEl::CurveTo(Point::new(12.552285, 20.0), Point::new(13.0, 19.552285), Point::new(13.0, 19.0)),
        PathEl::CurveTo(Point::new(13.0, 18.447715), Point::new(12.552285, 18.0), Point::new(12.0, 18.0)),
        PathEl::CurveTo(Point::new(11.447715, 18.0), Point::new(11.0, 18.447715), Point::new(11.0, 19.0)),
        PathEl::MoveTo(Point::new(11.0, 5.0)),
        PathEl::CurveTo(Point::new(11.0, 5.552285), Point::new(11.447715, 6.0), Point::new(12.0, 6.0)),
        PathEl::CurveTo(Point::new(12.552285, 6.0), Point::new(13.0, 5.552285), Point::new(13.0, 5.0)),
        PathEl::CurveTo(Point::new(13.0, 4.447715), Point::new(12.552285, 4.0), Point::new(12.0, 4.0)),
        PathEl::CurveTo(Point::new(11.447715, 4.0), Point::new(11.0, 4.447715), Point::new(11.0, 5.0)),
    ],
};

/// Tabler outline `download`.
#[rustfmt::skip]
pub const DOWNLOAD: Icon = Icon {
    name: "download",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 17.0)),
        PathEl::LineTo(Point::new(4.0, 19.0)),
        PathEl::CurveTo(Point::new(4.0, 20.104569), Point::new(4.895431, 21.0), Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(18.0, 21.0)),
        PathEl::CurveTo(Point::new(19.104569, 21.0), Point::new(20.0, 20.104569), Point::new(20.0, 19.0)),
        PathEl::LineTo(Point::new(20.0, 17.0)),
        PathEl::MoveTo(Point::new(7.0, 11.0)),
        PathEl::LineTo(Point::new(12.0, 16.0)),
        PathEl::LineTo(Point::new(17.0, 11.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 16.0)),
    ],
};

/// Tabler outline `external-link`.
#[rustfmt::skip]
pub const EXTERNAL_LINK: Icon = Icon {
    name: "external-link",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 6.0)),
        PathEl::LineTo(Point::new(6.0, 6.0)),
        PathEl::CurveTo(Point::new(4.895431, 6.0), Point::new(4.0, 6.895431), Point::new(4.0, 8.0)),
        PathEl::LineTo(Point::new(4.0, 18.0)),
        PathEl::CurveTo(Point::new(4.0, 19.104569), Point::new(4.895431, 20.0), Point::new(6.0, 20.0)),
        PathEl::LineTo(Point::new(16.0, 20.0)),
        PathEl::CurveTo(Point::new(17.104569, 20.0), Point::new(18.0, 19.104569), Point::new(18.0, 18.0)),
        PathEl::LineTo(Point::new(18.0, 12.0)),
        PathEl::MoveTo(Point::new(11.0, 13.0)),
        PathEl::LineTo(Point::new(20.0, 4.0)),
        PathEl::MoveTo(Point::new(15.0, 4.0)),
        PathEl::LineTo(Point::new(20.0, 4.0)),
        PathEl::LineTo(Point::new(20.0, 9.0)),
    ],
};

/// Tabler outline `eye`.
#[rustfmt::skip]
pub const EYE: Icon = Icon {
    name: "eye",
    els: &[
        PathEl::MoveTo(Point::new(10.0, 12.0)),
        PathEl::CurveTo(Point::new(10.0, 13.104569), Point::new(10.895431, 14.0), Point::new(12.0, 14.0)),
        PathEl::CurveTo(Point::new(13.104569, 14.0), Point::new(14.0, 13.104569), Point::new(14.0, 12.0)),
        PathEl::CurveTo(Point::new(14.0, 10.895431), Point::new(13.104569, 10.0), Point::new(12.0, 10.0)),
        PathEl::CurveTo(Point::new(10.895431, 10.0), Point::new(10.0, 10.895431), Point::new(10.0, 12.0)),
        PathEl::MoveTo(Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(18.6, 16.0), Point::new(15.6, 18.0), Point::new(12.0, 18.0)),
        PathEl::CurveTo(Point::new(8.4, 18.0), Point::new(5.4, 16.0), Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(5.4, 8.0), Point::new(8.4, 6.0), Point::new(12.0, 6.0)),
        PathEl::CurveTo(Point::new(15.6, 6.0), Point::new(18.6, 8.0), Point::new(21.0, 12.0)),
    ],
};

/// Tabler outline `eye-off`.
#[rustfmt::skip]
pub const EYE_OFF: Icon = Icon {
    name: "eye-off",
    els: &[
        PathEl::MoveTo(Point::new(10.585, 10.587)),
        PathEl::CurveTo(Point::new(9.804069, 11.368207), Point::new(9.804293, 12.634569), Point::new(10.5855, 13.4155)),
        PathEl::CurveTo(Point::new(11.366707, 14.196431), Point::new(12.633069, 14.196207), Point::new(13.414, 13.415)),
        PathEl::MoveTo(Point::new(16.681, 16.673)),
        PathEl::CurveTo(Point::new(15.27824, 17.55065), Point::new(13.654656, 18.010914), Point::new(12.0, 18.0)),
        PathEl::CurveTo(Point::new(8.4, 18.0), Point::new(5.4, 16.0), Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(4.272, 9.88), Point::new(5.712, 8.322), Point::new(7.32, 7.326)),
        PathEl::MoveTo(Point::new(10.18, 6.18)),
        PathEl::CurveTo(Point::new(10.779037, 6.058731), Point::new(11.388813, 5.998424), Point::new(12.0, 6.0)),
        PathEl::CurveTo(Point::new(15.6, 6.0), Point::new(18.6, 8.0), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(20.334, 13.11), Point::new(19.621, 14.067), Point::new(18.862, 14.87)),
        PathEl::MoveTo(Point::new(3.0, 3.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
    ],
};

/// Tabler outline `file`.
#[rustfmt::skip]
pub const FILE: Icon = Icon {
    name: "file",
    els: &[
        PathEl::MoveTo(Point::new(14.0, 3.0)),
        PathEl::LineTo(Point::new(14.0, 7.0)),
        PathEl::CurveTo(Point::new(14.0, 7.552285), Point::new(14.447715, 8.0), Point::new(15.0, 8.0)),
        PathEl::LineTo(Point::new(19.0, 8.0)),
        PathEl::MoveTo(Point::new(17.0, 21.0)),
        PathEl::LineTo(Point::new(7.0, 21.0)),
        PathEl::CurveTo(Point::new(5.895431, 21.0), Point::new(5.0, 20.104569), Point::new(5.0, 19.0)),
        PathEl::LineTo(Point::new(5.0, 5.0)),
        PathEl::CurveTo(Point::new(5.0, 3.895431), Point::new(5.895431, 3.0), Point::new(7.0, 3.0)),
        PathEl::LineTo(Point::new(14.0, 3.0)),
        PathEl::LineTo(Point::new(19.0, 8.0)),
        PathEl::LineTo(Point::new(19.0, 19.0)),
        PathEl::CurveTo(Point::new(19.0, 20.104569), Point::new(18.104569, 21.0), Point::new(17.0, 21.0)),
    ],
};

/// Tabler outline `file-import`.
#[rustfmt::skip]
pub const FILE_IMPORT: Icon = Icon {
    name: "file-import",
    els: &[
        PathEl::MoveTo(Point::new(14.0, 3.0)),
        PathEl::LineTo(Point::new(14.0, 7.0)),
        PathEl::CurveTo(Point::new(14.0, 7.552285), Point::new(14.447715, 8.0), Point::new(15.0, 8.0)),
        PathEl::LineTo(Point::new(19.0, 8.0)),
        PathEl::MoveTo(Point::new(5.0, 13.0)),
        PathEl::LineTo(Point::new(5.0, 5.0)),
        PathEl::CurveTo(Point::new(5.0, 3.895431), Point::new(5.895431, 3.0), Point::new(7.0, 3.0)),
        PathEl::LineTo(Point::new(14.0, 3.0)),
        PathEl::LineTo(Point::new(19.0, 8.0)),
        PathEl::LineTo(Point::new(19.0, 19.0)),
        PathEl::CurveTo(Point::new(19.0, 20.104569), Point::new(18.104569, 21.0), Point::new(17.0, 21.0)),
        PathEl::LineTo(Point::new(11.5, 21.0)),
        PathEl::MoveTo(Point::new(2.0, 19.0)),
        PathEl::LineTo(Point::new(9.0, 19.0)),
        PathEl::MoveTo(Point::new(6.0, 16.0)),
        PathEl::LineTo(Point::new(9.0, 19.0)),
        PathEl::LineTo(Point::new(6.0, 22.0)),
    ],
};

/// Tabler outline `filter`.
#[rustfmt::skip]
pub const FILTER: Icon = Icon {
    name: "filter",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 4.0)),
        PathEl::LineTo(Point::new(20.0, 4.0)),
        PathEl::LineTo(Point::new(20.0, 6.172)),
        PathEl::CurveTo(Point::new(19.999887, 6.70239), Point::new(19.789099, 7.211015), Point::new(19.414, 7.586)),
        PathEl::LineTo(Point::new(15.0, 12.0)),
        PathEl::LineTo(Point::new(15.0, 19.0)),
        PathEl::LineTo(Point::new(9.0, 21.0)),
        PathEl::LineTo(Point::new(9.0, 12.5)),
        PathEl::LineTo(Point::new(4.52, 7.572)),
        PathEl::CurveTo(Point::new(4.185447, 7.203926), Point::new(4.000053, 6.724397), Point::new(4.0, 6.227)),
        PathEl::LineTo(Point::new(4.0, 4.0)),
    ],
};

/// Tabler outline `fingerprint`.
#[rustfmt::skip]
pub const FINGERPRINT: Icon = Icon {
    name: "fingerprint",
    els: &[
        PathEl::MoveTo(Point::new(18.9, 7.0)),
        PathEl::CurveTo(Point::new(19.804453, 8.501182), Point::new(20.190917, 10.257836), Point::new(20.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 13.0)),
        PathEl::CurveTo(Point::new(19.99883, 14.052871), Point::new(20.274734, 15.087512), Point::new(20.8, 16.0)),
        PathEl::MoveTo(Point::new(8.0, 11.0)),
        PathEl::CurveTo(Point::new(8.0, 8.790861), Point::new(9.790861, 7.0), Point::new(12.0, 7.0)),
        PathEl::CurveTo(Point::new(14.209139, 7.0), Point::new(16.0, 8.790861), Point::new(16.0, 11.0)),
        PathEl::LineTo(Point::new(16.0, 12.0)),
        PathEl::CurveTo(Point::new(16.0, 14.163702), Point::new(16.701779, 16.269038), Point::new(18.0, 18.0)),
        PathEl::MoveTo(Point::new(12.0, 11.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::CurveTo(Point::new(11.996808, 15.859397), Point::new(12.869249, 18.65121), Point::new(14.5, 21.0)),
        PathEl::MoveTo(Point::new(8.0, 15.0)),
        PathEl::CurveTo(Point::new(8.244703, 17.089833), Point::new(8.853927, 19.120578), Point::new(9.8, 21.0)),
        PathEl::MoveTo(Point::new(4.9, 19.0)),
        PathEl::CurveTo(Point::new(4.225248, 16.730305), Point::new(3.921339, 14.366563), Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(4.0, 11.0)),
        PathEl::CurveTo(Point::new(3.992196, 8.137983), Point::new(5.513904, 5.489821), Point::new(7.990543, 4.055434)),
        PathEl::CurveTo(Point::new(10.467182, 2.621048), Point::new(13.521417, 2.618975), Point::new(16.0, 4.05)),
    ],
};

/// Tabler outline `flask`.
#[rustfmt::skip]
pub const FLASK: Icon = Icon {
    name: "flask",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 3.0)),
        PathEl::LineTo(Point::new(15.0, 3.0)),
        PathEl::MoveTo(Point::new(10.0, 9.0)),
        PathEl::LineTo(Point::new(14.0, 9.0)),
        PathEl::MoveTo(Point::new(10.0, 3.0)),
        PathEl::LineTo(Point::new(10.0, 9.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(5.902182, 20.196784), Point::new(5.902453, 20.428081), Point::new(6.00073, 20.624635)),
        PathEl::CurveTo(Point::new(6.099007, 20.82119), Point::new(6.283883, 20.960184), Point::new(6.5, 21.0)),
        PathEl::LineTo(Point::new(17.5, 21.0)),
        PathEl::CurveTo(Point::new(17.716117, 20.960184), Point::new(17.900993, 20.82119), Point::new(17.99927, 20.624635)),
        PathEl::CurveTo(Point::new(18.097547, 20.428081), Point::new(18.097818, 20.196784), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(14.0, 9.0)),
        PathEl::LineTo(Point::new(14.0, 3.0)),
    ],
};

/// Tabler outline `fold`.
#[rustfmt::skip]
pub const FOLD: Icon = Icon {
    name: "fold",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(12.0, 9.0)),
        PathEl::LineTo(Point::new(15.0, 6.0)),
        PathEl::MoveTo(Point::new(9.0, 6.0)),
        PathEl::LineTo(Point::new(12.0, 9.0)),
        PathEl::MoveTo(Point::new(12.0, 21.0)),
        PathEl::LineTo(Point::new(12.0, 15.0)),
        PathEl::LineTo(Point::new(15.0, 18.0)),
        PathEl::MoveTo(Point::new(9.0, 18.0)),
        PathEl::LineTo(Point::new(12.0, 15.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(5.0, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 12.0)),
        PathEl::LineTo(Point::new(10.0, 12.0)),
        PathEl::MoveTo(Point::new(14.0, 12.0)),
        PathEl::LineTo(Point::new(15.0, 12.0)),
        PathEl::MoveTo(Point::new(19.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
    ],
};

/// Tabler outline `folder`.
#[rustfmt::skip]
pub const FOLDER: Icon = Icon {
    name: "folder",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 4.0)),
        PathEl::LineTo(Point::new(9.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(19.0, 7.0)),
        PathEl::CurveTo(Point::new(20.104569, 7.0), Point::new(21.0, 7.895431), Point::new(21.0, 9.0)),
        PathEl::LineTo(Point::new(21.0, 17.0)),
        PathEl::CurveTo(Point::new(21.0, 18.104569), Point::new(20.104569, 19.0), Point::new(19.0, 19.0)),
        PathEl::LineTo(Point::new(5.0, 19.0)),
        PathEl::CurveTo(Point::new(3.895431, 19.0), Point::new(3.0, 18.104569), Point::new(3.0, 17.0)),
        PathEl::LineTo(Point::new(3.0, 6.0)),
        PathEl::CurveTo(Point::new(3.0, 4.895431), Point::new(3.895431, 4.0), Point::new(5.0, 4.0)),
    ],
};

/// Tabler outline `git-branch`.
#[rustfmt::skip]
pub const GIT_BRANCH: Icon = Icon {
    name: "git-branch",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 18.0)),
        PathEl::CurveTo(Point::new(5.0, 19.104569), Point::new(5.895431, 20.0), Point::new(7.0, 20.0)),
        PathEl::CurveTo(Point::new(8.104569, 20.0), Point::new(9.0, 19.104569), Point::new(9.0, 18.0)),
        PathEl::CurveTo(Point::new(9.0, 16.895431), Point::new(8.104569, 16.0), Point::new(7.0, 16.0)),
        PathEl::CurveTo(Point::new(5.895431, 16.0), Point::new(5.0, 16.895431), Point::new(5.0, 18.0)),
        PathEl::MoveTo(Point::new(5.0, 6.0)),
        PathEl::CurveTo(Point::new(5.0, 7.104569), Point::new(5.895431, 8.0), Point::new(7.0, 8.0)),
        PathEl::CurveTo(Point::new(8.104569, 8.0), Point::new(9.0, 7.104569), Point::new(9.0, 6.0)),
        PathEl::CurveTo(Point::new(9.0, 4.895431), Point::new(8.104569, 4.0), Point::new(7.0, 4.0)),
        PathEl::CurveTo(Point::new(5.895431, 4.0), Point::new(5.0, 4.895431), Point::new(5.0, 6.0)),
        PathEl::MoveTo(Point::new(15.0, 6.0)),
        PathEl::CurveTo(Point::new(15.0, 7.104569), Point::new(15.895431, 8.0), Point::new(17.0, 8.0)),
        PathEl::CurveTo(Point::new(18.104569, 8.0), Point::new(19.0, 7.104569), Point::new(19.0, 6.0)),
        PathEl::CurveTo(Point::new(19.0, 4.895431), Point::new(18.104569, 4.0), Point::new(17.0, 4.0)),
        PathEl::CurveTo(Point::new(15.895431, 4.0), Point::new(15.0, 4.895431), Point::new(15.0, 6.0)),
        PathEl::MoveTo(Point::new(7.0, 8.0)),
        PathEl::LineTo(Point::new(7.0, 16.0)),
        PathEl::MoveTo(Point::new(9.0, 18.0)),
        PathEl::LineTo(Point::new(15.0, 18.0)),
        PathEl::CurveTo(Point::new(16.104569, 18.0), Point::new(17.0, 17.104569), Point::new(17.0, 16.0)),
        PathEl::LineTo(Point::new(17.0, 11.0)),
        PathEl::MoveTo(Point::new(14.0, 14.0)),
        PathEl::LineTo(Point::new(17.0, 11.0)),
        PathEl::LineTo(Point::new(20.0, 14.0)),
    ],
};

/// Tabler outline `grid-dots`.
#[rustfmt::skip]
pub const GRID_DOTS: Icon = Icon {
    name: "grid-dots",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 5.0)),
        PathEl::CurveTo(Point::new(4.0, 5.552285), Point::new(4.447715, 6.0), Point::new(5.0, 6.0)),
        PathEl::CurveTo(Point::new(5.552285, 6.0), Point::new(6.0, 5.552285), Point::new(6.0, 5.0)),
        PathEl::CurveTo(Point::new(6.0, 4.447715), Point::new(5.552285, 4.0), Point::new(5.0, 4.0)),
        PathEl::CurveTo(Point::new(4.447715, 4.0), Point::new(4.0, 4.447715), Point::new(4.0, 5.0)),
        PathEl::MoveTo(Point::new(11.0, 5.0)),
        PathEl::CurveTo(Point::new(11.0, 5.552285), Point::new(11.447715, 6.0), Point::new(12.0, 6.0)),
        PathEl::CurveTo(Point::new(12.552285, 6.0), Point::new(13.0, 5.552285), Point::new(13.0, 5.0)),
        PathEl::CurveTo(Point::new(13.0, 4.447715), Point::new(12.552285, 4.0), Point::new(12.0, 4.0)),
        PathEl::CurveTo(Point::new(11.447715, 4.0), Point::new(11.0, 4.447715), Point::new(11.0, 5.0)),
        PathEl::MoveTo(Point::new(18.0, 5.0)),
        PathEl::CurveTo(Point::new(18.0, 5.552285), Point::new(18.447715, 6.0), Point::new(19.0, 6.0)),
        PathEl::CurveTo(Point::new(19.552285, 6.0), Point::new(20.0, 5.552285), Point::new(20.0, 5.0)),
        PathEl::CurveTo(Point::new(20.0, 4.447715), Point::new(19.552285, 4.0), Point::new(19.0, 4.0)),
        PathEl::CurveTo(Point::new(18.447715, 4.0), Point::new(18.0, 4.447715), Point::new(18.0, 5.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::CurveTo(Point::new(4.0, 12.552285), Point::new(4.447715, 13.0), Point::new(5.0, 13.0)),
        PathEl::CurveTo(Point::new(5.552285, 13.0), Point::new(6.0, 12.552285), Point::new(6.0, 12.0)),
        PathEl::CurveTo(Point::new(6.0, 11.447715), Point::new(5.552285, 11.0), Point::new(5.0, 11.0)),
        PathEl::CurveTo(Point::new(4.447715, 11.0), Point::new(4.0, 11.447715), Point::new(4.0, 12.0)),
        PathEl::MoveTo(Point::new(11.0, 12.0)),
        PathEl::CurveTo(Point::new(11.0, 12.552285), Point::new(11.447715, 13.0), Point::new(12.0, 13.0)),
        PathEl::CurveTo(Point::new(12.552285, 13.0), Point::new(13.0, 12.552285), Point::new(13.0, 12.0)),
        PathEl::CurveTo(Point::new(13.0, 11.447715), Point::new(12.552285, 11.0), Point::new(12.0, 11.0)),
        PathEl::CurveTo(Point::new(11.447715, 11.0), Point::new(11.0, 11.447715), Point::new(11.0, 12.0)),
        PathEl::MoveTo(Point::new(18.0, 12.0)),
        PathEl::CurveTo(Point::new(18.0, 12.552285), Point::new(18.447715, 13.0), Point::new(19.0, 13.0)),
        PathEl::CurveTo(Point::new(19.552285, 13.0), Point::new(20.0, 12.552285), Point::new(20.0, 12.0)),
        PathEl::CurveTo(Point::new(20.0, 11.447715), Point::new(19.552285, 11.0), Point::new(19.0, 11.0)),
        PathEl::CurveTo(Point::new(18.447715, 11.0), Point::new(18.0, 11.447715), Point::new(18.0, 12.0)),
        PathEl::MoveTo(Point::new(4.0, 19.0)),
        PathEl::CurveTo(Point::new(4.0, 19.552285), Point::new(4.447715, 20.0), Point::new(5.0, 20.0)),
        PathEl::CurveTo(Point::new(5.552285, 20.0), Point::new(6.0, 19.552285), Point::new(6.0, 19.0)),
        PathEl::CurveTo(Point::new(6.0, 18.447715), Point::new(5.552285, 18.0), Point::new(5.0, 18.0)),
        PathEl::CurveTo(Point::new(4.447715, 18.0), Point::new(4.0, 18.447715), Point::new(4.0, 19.0)),
        PathEl::MoveTo(Point::new(11.0, 19.0)),
        PathEl::CurveTo(Point::new(11.0, 19.552285), Point::new(11.447715, 20.0), Point::new(12.0, 20.0)),
        PathEl::CurveTo(Point::new(12.552285, 20.0), Point::new(13.0, 19.552285), Point::new(13.0, 19.0)),
        PathEl::CurveTo(Point::new(13.0, 18.447715), Point::new(12.552285, 18.0), Point::new(12.0, 18.0)),
        PathEl::CurveTo(Point::new(11.447715, 18.0), Point::new(11.0, 18.447715), Point::new(11.0, 19.0)),
        PathEl::MoveTo(Point::new(18.0, 19.0)),
        PathEl::CurveTo(Point::new(18.0, 19.552285), Point::new(18.447715, 20.0), Point::new(19.0, 20.0)),
        PathEl::CurveTo(Point::new(19.552285, 20.0), Point::new(20.0, 19.552285), Point::new(20.0, 19.0)),
        PathEl::CurveTo(Point::new(20.0, 18.447715), Point::new(19.552285, 18.0), Point::new(19.0, 18.0)),
        PathEl::CurveTo(Point::new(18.447715, 18.0), Point::new(18.0, 18.447715), Point::new(18.0, 19.0)),
    ],
};

/// Tabler outline `grip-vertical`.
#[rustfmt::skip]
pub const GRIP_VERTICAL: Icon = Icon {
    name: "grip-vertical",
    els: &[
        PathEl::MoveTo(Point::new(8.0, 5.0)),
        PathEl::CurveTo(Point::new(8.0, 5.552285), Point::new(8.447715, 6.0), Point::new(9.0, 6.0)),
        PathEl::CurveTo(Point::new(9.552285, 6.0), Point::new(10.0, 5.552285), Point::new(10.0, 5.0)),
        PathEl::CurveTo(Point::new(10.0, 4.447715), Point::new(9.552285, 4.0), Point::new(9.0, 4.0)),
        PathEl::CurveTo(Point::new(8.447715, 4.0), Point::new(8.0, 4.447715), Point::new(8.0, 5.0)),
        PathEl::MoveTo(Point::new(8.0, 12.0)),
        PathEl::CurveTo(Point::new(8.0, 12.552285), Point::new(8.447715, 13.0), Point::new(9.0, 13.0)),
        PathEl::CurveTo(Point::new(9.552285, 13.0), Point::new(10.0, 12.552285), Point::new(10.0, 12.0)),
        PathEl::CurveTo(Point::new(10.0, 11.447715), Point::new(9.552285, 11.0), Point::new(9.0, 11.0)),
        PathEl::CurveTo(Point::new(8.447715, 11.0), Point::new(8.0, 11.447715), Point::new(8.0, 12.0)),
        PathEl::MoveTo(Point::new(8.0, 19.0)),
        PathEl::CurveTo(Point::new(8.0, 19.552285), Point::new(8.447715, 20.0), Point::new(9.0, 20.0)),
        PathEl::CurveTo(Point::new(9.552285, 20.0), Point::new(10.0, 19.552285), Point::new(10.0, 19.0)),
        PathEl::CurveTo(Point::new(10.0, 18.447715), Point::new(9.552285, 18.0), Point::new(9.0, 18.0)),
        PathEl::CurveTo(Point::new(8.447715, 18.0), Point::new(8.0, 18.447715), Point::new(8.0, 19.0)),
        PathEl::MoveTo(Point::new(14.0, 5.0)),
        PathEl::CurveTo(Point::new(14.0, 5.552285), Point::new(14.447715, 6.0), Point::new(15.0, 6.0)),
        PathEl::CurveTo(Point::new(15.552285, 6.0), Point::new(16.0, 5.552285), Point::new(16.0, 5.0)),
        PathEl::CurveTo(Point::new(16.0, 4.447715), Point::new(15.552285, 4.0), Point::new(15.0, 4.0)),
        PathEl::CurveTo(Point::new(14.447715, 4.0), Point::new(14.0, 4.447715), Point::new(14.0, 5.0)),
        PathEl::MoveTo(Point::new(14.0, 12.0)),
        PathEl::CurveTo(Point::new(14.0, 12.552285), Point::new(14.447715, 13.0), Point::new(15.0, 13.0)),
        PathEl::CurveTo(Point::new(15.552285, 13.0), Point::new(16.0, 12.552285), Point::new(16.0, 12.0)),
        PathEl::CurveTo(Point::new(16.0, 11.447715), Point::new(15.552285, 11.0), Point::new(15.0, 11.0)),
        PathEl::CurveTo(Point::new(14.447715, 11.0), Point::new(14.0, 11.447715), Point::new(14.0, 12.0)),
        PathEl::MoveTo(Point::new(14.0, 19.0)),
        PathEl::CurveTo(Point::new(14.0, 19.552285), Point::new(14.447715, 20.0), Point::new(15.0, 20.0)),
        PathEl::CurveTo(Point::new(15.552285, 20.0), Point::new(16.0, 19.552285), Point::new(16.0, 19.0)),
        PathEl::CurveTo(Point::new(16.0, 18.447715), Point::new(15.552285, 18.0), Point::new(15.0, 18.0)),
        PathEl::CurveTo(Point::new(14.447715, 18.0), Point::new(14.0, 18.447715), Point::new(14.0, 19.0)),
    ],
};

/// Tabler outline `hash`.
#[rustfmt::skip]
pub const HASH: Icon = Icon {
    name: "hash",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 9.0)),
        PathEl::LineTo(Point::new(19.0, 9.0)),
        PathEl::MoveTo(Point::new(5.0, 15.0)),
        PathEl::LineTo(Point::new(19.0, 15.0)),
        PathEl::MoveTo(Point::new(11.0, 4.0)),
        PathEl::LineTo(Point::new(7.0, 20.0)),
        PathEl::MoveTo(Point::new(17.0, 4.0)),
        PathEl::LineTo(Point::new(13.0, 20.0)),
    ],
};

/// Tabler outline `hierarchy`.
#[rustfmt::skip]
pub const HIERARCHY: Icon = Icon {
    name: "hierarchy",
    els: &[
        PathEl::MoveTo(Point::new(10.0, 5.0)),
        PathEl::CurveTo(Point::new(10.0, 6.104569), Point::new(10.895431, 7.0), Point::new(12.0, 7.0)),
        PathEl::CurveTo(Point::new(13.104569, 7.0), Point::new(14.0, 6.104569), Point::new(14.0, 5.0)),
        PathEl::CurveTo(Point::new(14.0, 3.895431), Point::new(13.104569, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(10.895431, 3.0), Point::new(10.0, 3.895431), Point::new(10.0, 5.0)),
        PathEl::MoveTo(Point::new(3.0, 19.0)),
        PathEl::CurveTo(Point::new(3.0, 20.104569), Point::new(3.895431, 21.0), Point::new(5.0, 21.0)),
        PathEl::CurveTo(Point::new(6.104569, 21.0), Point::new(7.0, 20.104569), Point::new(7.0, 19.0)),
        PathEl::CurveTo(Point::new(7.0, 17.895431), Point::new(6.104569, 17.0), Point::new(5.0, 17.0)),
        PathEl::CurveTo(Point::new(3.895431, 17.0), Point::new(3.0, 17.895431), Point::new(3.0, 19.0)),
        PathEl::MoveTo(Point::new(17.0, 19.0)),
        PathEl::CurveTo(Point::new(17.0, 20.104569), Point::new(17.895431, 21.0), Point::new(19.0, 21.0)),
        PathEl::CurveTo(Point::new(20.104569, 21.0), Point::new(21.0, 20.104569), Point::new(21.0, 19.0)),
        PathEl::CurveTo(Point::new(21.0, 17.895431), Point::new(20.104569, 17.0), Point::new(19.0, 17.0)),
        PathEl::CurveTo(Point::new(17.895431, 17.0), Point::new(17.0, 17.895431), Point::new(17.0, 19.0)),
        PathEl::MoveTo(Point::new(6.5, 17.5)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::LineTo(Point::new(17.5, 17.5)),
        PathEl::MoveTo(Point::new(12.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
    ],
};

/// Tabler outline `home`.
#[rustfmt::skip]
pub const HOME: Icon = Icon {
    name: "home",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 12.0)),
        PathEl::LineTo(Point::new(3.0, 12.0)),
        PathEl::LineTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(21.0, 12.0)),
        PathEl::LineTo(Point::new(19.0, 12.0)),
        PathEl::MoveTo(Point::new(5.0, 12.0)),
        PathEl::LineTo(Point::new(5.0, 19.0)),
        PathEl::CurveTo(Point::new(5.0, 20.104569), Point::new(5.895431, 21.0), Point::new(7.0, 21.0)),
        PathEl::LineTo(Point::new(17.0, 21.0)),
        PathEl::CurveTo(Point::new(18.104569, 21.0), Point::new(19.0, 20.104569), Point::new(19.0, 19.0)),
        PathEl::LineTo(Point::new(19.0, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 21.0)),
        PathEl::LineTo(Point::new(9.0, 15.0)),
        PathEl::CurveTo(Point::new(9.0, 13.895431), Point::new(9.895431, 13.0), Point::new(11.0, 13.0)),
        PathEl::LineTo(Point::new(13.0, 13.0)),
        PathEl::CurveTo(Point::new(14.104569, 13.0), Point::new(15.0, 13.895431), Point::new(15.0, 15.0)),
        PathEl::LineTo(Point::new(15.0, 21.0)),
    ],
};

/// Tabler outline `hourglass`.
#[rustfmt::skip]
pub const HOURGLASS: Icon = Icon {
    name: "hourglass",
    els: &[
        PathEl::MoveTo(Point::new(6.5, 7.0)),
        PathEl::LineTo(Point::new(17.5, 7.0)),
        PathEl::MoveTo(Point::new(6.5, 17.0)),
        PathEl::LineTo(Point::new(17.5, 17.0)),
        PathEl::MoveTo(Point::new(6.0, 20.0)),
        PathEl::LineTo(Point::new(6.0, 18.0)),
        PathEl::CurveTo(Point::new(6.0, 14.686292), Point::new(8.686292, 12.0), Point::new(12.0, 12.0)),
        PathEl::CurveTo(Point::new(15.313708, 12.0), Point::new(18.0, 14.686292), Point::new(18.0, 18.0)),
        PathEl::LineTo(Point::new(18.0, 20.0)),
        PathEl::CurveTo(Point::new(18.0, 20.552285), Point::new(17.552285, 21.0), Point::new(17.0, 21.0)),
        PathEl::LineTo(Point::new(7.0, 21.0)),
        PathEl::CurveTo(Point::new(6.447715, 21.0), Point::new(6.0, 20.552285), Point::new(6.0, 20.0)),
        PathEl::MoveTo(Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(6.0, 6.0)),
        PathEl::CurveTo(Point::new(6.0, 9.313708), Point::new(8.686292, 12.0), Point::new(12.0, 12.0)),
        PathEl::CurveTo(Point::new(15.313708, 12.0), Point::new(18.0, 9.313708), Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(18.0, 3.447715), Point::new(17.552285, 3.0), Point::new(17.0, 3.0)),
        PathEl::LineTo(Point::new(7.0, 3.0)),
        PathEl::CurveTo(Point::new(6.447715, 3.0), Point::new(6.0, 3.447715), Point::new(6.0, 4.0)),
    ],
};

/// Tabler outline `id`.
#[rustfmt::skip]
pub const ID: Icon = Icon {
    name: "id",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 7.0)),
        PathEl::CurveTo(Point::new(3.0, 5.343146), Point::new(4.343146, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(19.656854, 4.0), Point::new(21.0, 5.343146), Point::new(21.0, 7.0)),
        PathEl::LineTo(Point::new(21.0, 17.0)),
        PathEl::CurveTo(Point::new(21.0, 18.656854), Point::new(19.656854, 20.0), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(4.343146, 20.0), Point::new(3.0, 18.656854), Point::new(3.0, 17.0)),
        PathEl::LineTo(Point::new(3.0, 7.0)),
        PathEl::MoveTo(Point::new(7.0, 10.0)),
        PathEl::CurveTo(Point::new(7.0, 11.104569), Point::new(7.895431, 12.0), Point::new(9.0, 12.0)),
        PathEl::CurveTo(Point::new(10.104569, 12.0), Point::new(11.0, 11.104569), Point::new(11.0, 10.0)),
        PathEl::CurveTo(Point::new(11.0, 8.895431), Point::new(10.104569, 8.0), Point::new(9.0, 8.0)),
        PathEl::CurveTo(Point::new(7.895431, 8.0), Point::new(7.0, 8.895431), Point::new(7.0, 10.0)),
        PathEl::MoveTo(Point::new(15.0, 8.0)),
        PathEl::LineTo(Point::new(17.0, 8.0)),
        PathEl::MoveTo(Point::new(15.0, 12.0)),
        PathEl::LineTo(Point::new(17.0, 12.0)),
        PathEl::MoveTo(Point::new(7.0, 16.0)),
        PathEl::LineTo(Point::new(17.0, 16.0)),
    ],
};

/// Tabler outline `info-circle`.
#[rustfmt::skip]
pub const INFO_CIRCLE: Icon = Icon {
    name: "info-circle",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(12.0, 9.0)),
        PathEl::LineTo(Point::new(12.01, 9.0)),
        PathEl::MoveTo(Point::new(11.0, 12.0)),
        PathEl::LineTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(12.0, 16.0)),
        PathEl::LineTo(Point::new(13.0, 16.0)),
    ],
};

/// Tabler outline `json`.
#[rustfmt::skip]
pub const JSON: Icon = Icon {
    name: "json",
    els: &[
        PathEl::MoveTo(Point::new(20.0, 16.0)),
        PathEl::LineTo(Point::new(20.0, 8.0)),
        PathEl::LineTo(Point::new(23.0, 16.0)),
        PathEl::LineTo(Point::new(23.0, 8.0)),
        PathEl::MoveTo(Point::new(15.0, 8.0)),
        PathEl::CurveTo(Point::new(16.104569, 8.0), Point::new(17.0, 8.895431), Point::new(17.0, 10.0)),
        PathEl::LineTo(Point::new(17.0, 14.0)),
        PathEl::CurveTo(Point::new(17.0, 15.104569), Point::new(16.104569, 16.0), Point::new(15.0, 16.0)),
        PathEl::CurveTo(Point::new(13.895431, 16.0), Point::new(13.0, 15.104569), Point::new(13.0, 14.0)),
        PathEl::LineTo(Point::new(13.0, 10.0)),
        PathEl::CurveTo(Point::new(13.0, 8.895431), Point::new(13.895431, 8.0), Point::new(15.0, 8.0)),
        PathEl::MoveTo(Point::new(1.0, 8.0)),
        PathEl::LineTo(Point::new(4.0, 8.0)),
        PathEl::LineTo(Point::new(4.0, 14.5)),
        PathEl::CurveTo(Point::new(4.0, 15.328427), Point::new(3.328427, 16.0), Point::new(2.5, 16.0)),
        PathEl::CurveTo(Point::new(1.671573, 16.0), Point::new(1.0, 15.328427), Point::new(1.0, 14.5)),
        PathEl::LineTo(Point::new(1.0, 14.0)),
        PathEl::MoveTo(Point::new(7.0, 15.0)),
        PathEl::CurveTo(Point::new(7.0, 15.552285), Point::new(7.447715, 16.0), Point::new(8.0, 16.0)),
        PathEl::LineTo(Point::new(9.0, 16.0)),
        PathEl::CurveTo(Point::new(9.552285, 16.0), Point::new(10.0, 15.552285), Point::new(10.0, 15.0)),
        PathEl::LineTo(Point::new(10.0, 13.0)),
        PathEl::CurveTo(Point::new(10.0, 12.447715), Point::new(9.552285, 12.0), Point::new(9.0, 12.0)),
        PathEl::LineTo(Point::new(8.0, 12.0)),
        PathEl::CurveTo(Point::new(7.447715, 12.0), Point::new(7.0, 11.552285), Point::new(7.0, 11.0)),
        PathEl::LineTo(Point::new(7.0, 9.0)),
        PathEl::CurveTo(Point::new(7.0, 8.447715), Point::new(7.447715, 8.0), Point::new(8.0, 8.0)),
        PathEl::LineTo(Point::new(9.0, 8.0)),
        PathEl::CurveTo(Point::new(9.552285, 8.0), Point::new(10.0, 8.447715), Point::new(10.0, 9.0)),
    ],
};

/// Tabler outline `key`.
#[rustfmt::skip]
pub const KEY: Icon = Icon {
    name: "key",
    els: &[
        PathEl::MoveTo(Point::new(16.555, 3.843)),
        PathEl::LineTo(Point::new(20.157, 7.445)),
        PathEl::CurveTo(Point::new(20.696636, 7.984555), Point::new(20.999808, 8.716397), Point::new(20.999808, 9.4795)),
        PathEl::CurveTo(Point::new(20.999808, 10.242603), Point::new(20.696636, 10.974445), Point::new(20.157, 11.514)),
        PathEl::LineTo(Point::new(17.514, 14.157)),
        PathEl::CurveTo(Point::new(16.974445, 14.696636), Point::new(16.242603, 14.999808), Point::new(15.4795, 14.999808)),
        PathEl::CurveTo(Point::new(14.716397, 14.999808), Point::new(13.984555, 14.696636), Point::new(13.445, 14.157)),
        PathEl::LineTo(Point::new(13.144, 13.856)),
        PathEl::LineTo(Point::new(6.586, 20.414)),
        PathEl::CurveTo(Point::new(6.25372, 20.74623), Point::new(5.815075, 20.95086), Point::new(5.347, 20.992)),
        PathEl::LineTo(Point::new(5.172, 21.0)),
        PathEl::LineTo(Point::new(4.0, 21.0)),
        PathEl::CurveTo(Point::new(3.493025, 20.999933), Point::new(3.066316, 20.620493), Point::new(3.007, 20.117)),
        PathEl::LineTo(Point::new(3.0, 20.0)),
        PathEl::LineTo(Point::new(3.0, 18.828)),
        PathEl::CurveTo(Point::new(3.000115, 18.35845), Point::new(3.165434, 17.90391), Point::new(3.467, 17.544)),
        PathEl::LineTo(Point::new(3.586, 17.414)),
        PathEl::LineTo(Point::new(4.0, 17.0)),
        PathEl::LineTo(Point::new(6.0, 17.0)),
        PathEl::LineTo(Point::new(6.0, 15.0)),
        PathEl::LineTo(Point::new(8.0, 15.0)),
        PathEl::LineTo(Point::new(8.0, 13.0)),
        PathEl::LineTo(Point::new(10.144, 10.856)),
        PathEl::LineTo(Point::new(9.843, 10.555)),
        PathEl::CurveTo(Point::new(9.303364, 10.015445), Point::new(9.000192, 9.283603), Point::new(9.000192, 8.5205)),
        PathEl::CurveTo(Point::new(9.000192, 7.757397), Point::new(9.303364, 7.025555), Point::new(9.843, 6.486)),
        PathEl::LineTo(Point::new(12.486, 3.843)),
        PathEl::CurveTo(Point::new(13.025555, 3.303364), Point::new(13.757397, 3.000192), Point::new(14.5205, 3.000192)),
        PathEl::CurveTo(Point::new(15.283603, 3.000192), Point::new(16.015445, 3.303364), Point::new(16.555, 3.843)),
        PathEl::MoveTo(Point::new(15.0, 9.0)),
        PathEl::LineTo(Point::new(15.01, 9.0)),
    ],
};

/// Tabler outline `layout-columns`.
#[rustfmt::skip]
pub const LAYOUT_COLUMNS: Icon = Icon {
    name: "layout-columns",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 4.895431), Point::new(4.895431, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(19.104569, 4.0), Point::new(20.0, 4.895431), Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 18.0)),
        PathEl::CurveTo(Point::new(20.0, 19.104569), Point::new(19.104569, 20.0), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(4.895431, 20.0), Point::new(4.0, 19.104569), Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 20.0)),
    ],
};

/// Tabler outline `layout-sidebar`.
#[rustfmt::skip]
pub const LAYOUT_SIDEBAR: Icon = Icon {
    name: "layout-sidebar",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 4.895431), Point::new(4.895431, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(19.104569, 4.0), Point::new(20.0, 4.895431), Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 18.0)),
        PathEl::CurveTo(Point::new(20.0, 19.104569), Point::new(19.104569, 20.0), Point::new(18.0, 20.0)),
        PathEl::LineTo(Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(4.895431, 20.0), Point::new(4.0, 19.104569), Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::MoveTo(Point::new(9.0, 4.0)),
        PathEl::LineTo(Point::new(9.0, 20.0)),
    ],
};

/// Tabler outline `letter-case`.
#[rustfmt::skip]
pub const LETTER_CASE: Icon = Icon {
    name: "letter-case",
    els: &[
        PathEl::MoveTo(Point::new(14.0, 15.5)),
        PathEl::CurveTo(Point::new(14.0, 17.432997), Point::new(15.567003, 19.0), Point::new(17.5, 19.0)),
        PathEl::CurveTo(Point::new(19.432997, 19.0), Point::new(21.0, 17.432997), Point::new(21.0, 15.5)),
        PathEl::CurveTo(Point::new(21.0, 13.567003), Point::new(19.432997, 12.0), Point::new(17.5, 12.0)),
        PathEl::CurveTo(Point::new(15.567003, 12.0), Point::new(14.0, 13.567003), Point::new(14.0, 15.5)),
        PathEl::MoveTo(Point::new(3.0, 19.0)),
        PathEl::LineTo(Point::new(3.0, 8.5)),
        PathEl::CurveTo(Point::new(3.0, 6.567003), Point::new(4.567003, 5.0), Point::new(6.5, 5.0)),
        PathEl::CurveTo(Point::new(8.432997, 5.0), Point::new(10.0, 6.567003), Point::new(10.0, 8.5)),
        PathEl::LineTo(Point::new(10.0, 19.0)),
        PathEl::MoveTo(Point::new(3.0, 13.0)),
        PathEl::LineTo(Point::new(10.0, 13.0)),
        PathEl::MoveTo(Point::new(21.0, 12.0)),
        PathEl::LineTo(Point::new(21.0, 19.0)),
    ],
};

/// Tabler outline `link`.
#[rustfmt::skip]
pub const LINK: Icon = Icon {
    name: "link",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 15.0)),
        PathEl::LineTo(Point::new(15.0, 9.0)),
        PathEl::MoveTo(Point::new(11.0, 6.0)),
        PathEl::LineTo(Point::new(11.463, 5.464)),
        PathEl::CurveTo(Point::new(13.415879, 3.511397), Point::new(16.581897, 3.511621), Point::new(18.5345, 5.4645)),
        PathEl::CurveTo(Point::new(20.487103, 7.417379), Point::new(20.486879, 10.583397), Point::new(18.534, 12.536)),
        PathEl::LineTo(Point::new(18.0, 13.0)),
        PathEl::MoveTo(Point::new(13.0, 18.0)),
        PathEl::LineTo(Point::new(12.603, 18.534)),
        PathEl::CurveTo(Point::new(10.628512, 20.486504), Point::new(7.450488, 20.486504), Point::new(5.476, 18.534)),
        PathEl::CurveTo(Point::new(4.531418, 17.600009), Point::new(3.999858, 16.326873), Point::new(3.999858, 14.9985)),
        PathEl::CurveTo(Point::new(3.999858, 13.670127), Point::new(4.531418, 12.396991), Point::new(5.476, 11.463)),
        PathEl::LineTo(Point::new(6.0, 11.0)),
    ],
};

/// Tabler outline `list`.
#[rustfmt::skip]
pub const LIST: Icon = Icon {
    name: "list",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 6.0)),
        PathEl::MoveTo(Point::new(9.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
        PathEl::MoveTo(Point::new(9.0, 18.0)),
        PathEl::LineTo(Point::new(20.0, 18.0)),
        PathEl::MoveTo(Point::new(5.0, 6.0)),
        PathEl::LineTo(Point::new(5.0, 6.01)),
        PathEl::MoveTo(Point::new(5.0, 12.0)),
        PathEl::LineTo(Point::new(5.0, 12.01)),
        PathEl::MoveTo(Point::new(5.0, 18.0)),
        PathEl::LineTo(Point::new(5.0, 18.01)),
    ],
};

/// Tabler outline `list-details`.
#[rustfmt::skip]
pub const LIST_DETAILS: Icon = Icon {
    name: "list-details",
    els: &[
        PathEl::MoveTo(Point::new(13.0, 5.0)),
        PathEl::LineTo(Point::new(21.0, 5.0)),
        PathEl::MoveTo(Point::new(13.0, 9.0)),
        PathEl::LineTo(Point::new(18.0, 9.0)),
        PathEl::MoveTo(Point::new(13.0, 15.0)),
        PathEl::LineTo(Point::new(21.0, 15.0)),
        PathEl::MoveTo(Point::new(13.0, 19.0)),
        PathEl::LineTo(Point::new(18.0, 19.0)),
        PathEl::MoveTo(Point::new(3.0, 5.0)),
        PathEl::CurveTo(Point::new(3.0, 4.447715), Point::new(3.447715, 4.0), Point::new(4.0, 4.0)),
        PathEl::LineTo(Point::new(8.0, 4.0)),
        PathEl::CurveTo(Point::new(8.552285, 4.0), Point::new(9.0, 4.447715), Point::new(9.0, 5.0)),
        PathEl::LineTo(Point::new(9.0, 9.0)),
        PathEl::CurveTo(Point::new(9.0, 9.552285), Point::new(8.552285, 10.0), Point::new(8.0, 10.0)),
        PathEl::LineTo(Point::new(4.0, 10.0)),
        PathEl::CurveTo(Point::new(3.447715, 10.0), Point::new(3.0, 9.552285), Point::new(3.0, 9.0)),
        PathEl::LineTo(Point::new(3.0, 5.0)),
        PathEl::MoveTo(Point::new(3.0, 15.0)),
        PathEl::CurveTo(Point::new(3.0, 14.447715), Point::new(3.447715, 14.0), Point::new(4.0, 14.0)),
        PathEl::LineTo(Point::new(8.0, 14.0)),
        PathEl::CurveTo(Point::new(8.552285, 14.0), Point::new(9.0, 14.447715), Point::new(9.0, 15.0)),
        PathEl::LineTo(Point::new(9.0, 19.0)),
        PathEl::CurveTo(Point::new(9.0, 19.552285), Point::new(8.552285, 20.0), Point::new(8.0, 20.0)),
        PathEl::LineTo(Point::new(4.0, 20.0)),
        PathEl::CurveTo(Point::new(3.447715, 20.0), Point::new(3.0, 19.552285), Point::new(3.0, 19.0)),
        PathEl::LineTo(Point::new(3.0, 15.0)),
    ],
};

/// Tabler outline `list-numbers`.
#[rustfmt::skip]
pub const LIST_NUMBERS: Icon = Icon {
    name: "list-numbers",
    els: &[
        PathEl::MoveTo(Point::new(11.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 6.0)),
        PathEl::MoveTo(Point::new(11.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
        PathEl::MoveTo(Point::new(12.0, 18.0)),
        PathEl::LineTo(Point::new(20.0, 18.0)),
        PathEl::MoveTo(Point::new(4.0, 16.0)),
        PathEl::CurveTo(Point::new(4.0, 14.895431), Point::new(4.895431, 14.0), Point::new(6.0, 14.0)),
        PathEl::CurveTo(Point::new(7.104569, 14.0), Point::new(8.0, 14.895431), Point::new(8.0, 16.0)),
        PathEl::CurveTo(Point::new(8.0, 16.591), Point::new(7.5, 17.0), Point::new(7.0, 17.5)),
        PathEl::LineTo(Point::new(4.0, 20.0)),
        PathEl::LineTo(Point::new(8.0, 20.0)),
        PathEl::MoveTo(Point::new(6.0, 10.0)),
        PathEl::LineTo(Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
    ],
};

/// Tabler outline `loader-2`.
#[rustfmt::skip]
pub const LOADER_2: Icon = Icon {
    name: "loader-2",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
    ],
};

/// Tabler outline `lock`.
#[rustfmt::skip]
pub const LOCK: Icon = Icon {
    name: "lock",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 13.0)),
        PathEl::CurveTo(Point::new(5.0, 11.895431), Point::new(5.895431, 11.0), Point::new(7.0, 11.0)),
        PathEl::LineTo(Point::new(17.0, 11.0)),
        PathEl::CurveTo(Point::new(18.104569, 11.0), Point::new(19.0, 11.895431), Point::new(19.0, 13.0)),
        PathEl::LineTo(Point::new(19.0, 19.0)),
        PathEl::CurveTo(Point::new(19.0, 20.104569), Point::new(18.104569, 21.0), Point::new(17.0, 21.0)),
        PathEl::LineTo(Point::new(7.0, 21.0)),
        PathEl::CurveTo(Point::new(5.895431, 21.0), Point::new(5.0, 20.104569), Point::new(5.0, 19.0)),
        PathEl::LineTo(Point::new(5.0, 13.0)),
        PathEl::MoveTo(Point::new(11.0, 16.0)),
        PathEl::CurveTo(Point::new(11.0, 16.552285), Point::new(11.447715, 17.0), Point::new(12.0, 17.0)),
        PathEl::CurveTo(Point::new(12.552285, 17.0), Point::new(13.0, 16.552285), Point::new(13.0, 16.0)),
        PathEl::CurveTo(Point::new(13.0, 15.447715), Point::new(12.552285, 15.0), Point::new(12.0, 15.0)),
        PathEl::CurveTo(Point::new(11.447715, 15.0), Point::new(11.0, 15.447715), Point::new(11.0, 16.0)),
        PathEl::MoveTo(Point::new(8.0, 11.0)),
        PathEl::LineTo(Point::new(8.0, 7.0)),
        PathEl::CurveTo(Point::new(8.0, 4.790861), Point::new(9.790861, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(14.209139, 3.0), Point::new(16.0, 4.790861), Point::new(16.0, 7.0)),
        PathEl::LineTo(Point::new(16.0, 11.0)),
    ],
};

/// Tabler outline `mail`.
#[rustfmt::skip]
pub const MAIL: Icon = Icon {
    name: "mail",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 7.0)),
        PathEl::CurveTo(Point::new(3.0, 5.895431), Point::new(3.895431, 5.0), Point::new(5.0, 5.0)),
        PathEl::LineTo(Point::new(19.0, 5.0)),
        PathEl::CurveTo(Point::new(20.104569, 5.0), Point::new(21.0, 5.895431), Point::new(21.0, 7.0)),
        PathEl::LineTo(Point::new(21.0, 17.0)),
        PathEl::CurveTo(Point::new(21.0, 18.104569), Point::new(20.104569, 19.0), Point::new(19.0, 19.0)),
        PathEl::LineTo(Point::new(5.0, 19.0)),
        PathEl::CurveTo(Point::new(3.895431, 19.0), Point::new(3.0, 18.104569), Point::new(3.0, 17.0)),
        PathEl::LineTo(Point::new(3.0, 7.0)),
        PathEl::MoveTo(Point::new(3.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::LineTo(Point::new(21.0, 7.0)),
    ],
};

/// Tabler outline `mailbox`.
#[rustfmt::skip]
pub const MAILBOX: Icon = Icon {
    name: "mailbox",
    els: &[
        PathEl::MoveTo(Point::new(10.0, 21.0)),
        PathEl::LineTo(Point::new(10.0, 14.5)),
        PathEl::CurveTo(Point::new(10.0, 12.567003), Point::new(8.432997, 11.0), Point::new(6.5, 11.0)),
        PathEl::CurveTo(Point::new(4.567003, 11.0), Point::new(3.0, 12.567003), Point::new(3.0, 14.5)),
        PathEl::LineTo(Point::new(3.0, 21.0)),
        PathEl::LineTo(Point::new(21.0, 21.0)),
        PathEl::LineTo(Point::new(21.0, 15.0)),
        PathEl::CurveTo(Point::new(21.0, 12.790861), Point::new(19.209139, 11.0), Point::new(17.0, 11.0)),
        PathEl::LineTo(Point::new(6.5, 11.0)),
        PathEl::MoveTo(Point::new(12.0, 11.0)),
        PathEl::LineTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(16.0, 3.0)),
        PathEl::LineTo(Point::new(18.0, 5.0)),
        PathEl::LineTo(Point::new(16.0, 7.0)),
        PathEl::LineTo(Point::new(12.0, 7.0)),
        PathEl::MoveTo(Point::new(6.0, 15.0)),
        PathEl::LineTo(Point::new(7.0, 15.0)),
    ],
};

/// Tabler outline `map`.
#[rustfmt::skip]
pub const MAP: Icon = Icon {
    name: "map",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 7.0)),
        PathEl::LineTo(Point::new(9.0, 4.0)),
        PathEl::LineTo(Point::new(15.0, 7.0)),
        PathEl::LineTo(Point::new(21.0, 4.0)),
        PathEl::LineTo(Point::new(21.0, 17.0)),
        PathEl::LineTo(Point::new(15.0, 20.0)),
        PathEl::LineTo(Point::new(9.0, 17.0)),
        PathEl::LineTo(Point::new(3.0, 20.0)),
        PathEl::LineTo(Point::new(3.0, 7.0)),
        PathEl::MoveTo(Point::new(9.0, 4.0)),
        PathEl::LineTo(Point::new(9.0, 17.0)),
        PathEl::MoveTo(Point::new(15.0, 7.0)),
        PathEl::LineTo(Point::new(15.0, 20.0)),
    ],
};

/// Tabler outline `map-pin`.
#[rustfmt::skip]
pub const MAP_PIN: Icon = Icon {
    name: "map-pin",
    els: &[
        PathEl::MoveTo(Point::new(9.0, 11.0)),
        PathEl::CurveTo(Point::new(9.0, 12.656854), Point::new(10.343146, 14.0), Point::new(12.0, 14.0)),
        PathEl::CurveTo(Point::new(13.656854, 14.0), Point::new(15.0, 12.656854), Point::new(15.0, 11.0)),
        PathEl::CurveTo(Point::new(15.0, 9.343146), Point::new(13.656854, 8.0), Point::new(12.0, 8.0)),
        PathEl::CurveTo(Point::new(10.343146, 8.0), Point::new(9.0, 9.343146), Point::new(9.0, 11.0)),
        PathEl::MoveTo(Point::new(17.657, 16.657)),
        PathEl::LineTo(Point::new(13.414, 20.9)),
        PathEl::CurveTo(Point::new(12.633115, 21.680098), Point::new(11.367885, 21.680098), Point::new(10.587, 20.9)),
        PathEl::LineTo(Point::new(6.343, 16.657)),
        PathEl::CurveTo(Point::new(3.218924, 13.532763), Point::new(3.219011, 8.467518), Point::new(6.343194, 5.343389)),
        PathEl::CurveTo(Point::new(9.467378, 2.219259), Point::new(14.532622, 2.219259), Point::new(17.656806, 5.343389)),
        PathEl::CurveTo(Point::new(20.780989, 8.467518), Point::new(20.781076, 13.532763), Point::new(17.657, 16.657)),
    ],
};

/// Tabler outline `math-function`.
#[rustfmt::skip]
pub const MATH_FUNCTION: Icon = Icon {
    name: "math-function",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 19.0)),
        PathEl::CurveTo(Point::new(3.0, 20.104569), Point::new(3.895431, 21.0), Point::new(5.0, 21.0)),
        PathEl::CurveTo(Point::new(7.0, 21.0), Point::new(7.0, 17.0), Point::new(8.0, 12.0)),
        PathEl::CurveTo(Point::new(9.0, 7.0), Point::new(9.0, 3.0), Point::new(11.0, 3.0)),
        PathEl::CurveTo(Point::new(12.104569, 3.0), Point::new(13.0, 3.895431), Point::new(13.0, 5.0)),
        PathEl::MoveTo(Point::new(5.0, 12.0)),
        PathEl::LineTo(Point::new(11.0, 12.0)),
        PathEl::MoveTo(Point::new(15.0, 12.0)),
        PathEl::LineTo(Point::new(21.0, 18.0)),
        PathEl::MoveTo(Point::new(15.0, 18.0)),
        PathEl::LineTo(Point::new(21.0, 12.0)),
    ],
};

/// Tabler outline `maximize`.
#[rustfmt::skip]
pub const MAXIMIZE: Icon = Icon {
    name: "maximize",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 8.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 4.895431), Point::new(4.895431, 4.0), Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(8.0, 4.0)),
        PathEl::MoveTo(Point::new(4.0, 16.0)),
        PathEl::LineTo(Point::new(4.0, 18.0)),
        PathEl::CurveTo(Point::new(4.0, 19.104569), Point::new(4.895431, 20.0), Point::new(6.0, 20.0)),
        PathEl::LineTo(Point::new(8.0, 20.0)),
        PathEl::MoveTo(Point::new(16.0, 4.0)),
        PathEl::LineTo(Point::new(18.0, 4.0)),
        PathEl::CurveTo(Point::new(19.104569, 4.0), Point::new(20.0, 4.895431), Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 8.0)),
        PathEl::MoveTo(Point::new(16.0, 20.0)),
        PathEl::LineTo(Point::new(18.0, 20.0)),
        PathEl::CurveTo(Point::new(19.104569, 20.0), Point::new(20.0, 19.104569), Point::new(20.0, 18.0)),
        PathEl::LineTo(Point::new(20.0, 16.0)),
    ],
};

/// Tabler outline `medical-cross`.
#[rustfmt::skip]
pub const MEDICAL_CROSS: Icon = Icon {
    name: "medical-cross",
    els: &[
        PathEl::MoveTo(Point::new(13.0, 3.0)),
        PathEl::CurveTo(Point::new(13.552285, 3.0), Point::new(14.0, 3.447715), Point::new(14.0, 4.0)),
        PathEl::LineTo(Point::new(14.0, 8.535)),
        PathEl::LineTo(Point::new(17.928, 6.268)),
        PathEl::CurveTo(Point::new(18.40628, 5.991871), Point::new(19.01785, 6.155732), Point::new(19.294, 6.634)),
        PathEl::LineTo(Point::new(20.294, 8.366)),
        PathEl::CurveTo(Point::new(20.570129, 8.84428), Point::new(20.406268, 9.45585), Point::new(19.928, 9.732)),
        PathEl::LineTo(Point::new(16.001, 12.0)),
        PathEl::LineTo(Point::new(19.928, 14.269)),
        PathEl::CurveTo(Point::new(20.406268, 14.54515), Point::new(20.570129, 15.15672), Point::new(20.294, 15.635)),
        PathEl::LineTo(Point::new(19.294, 17.367)),
        PathEl::CurveTo(Point::new(19.01785, 17.845268), Point::new(18.40628, 18.009129), Point::new(17.928, 17.733)),
        PathEl::LineTo(Point::new(14.0, 15.464)),
        PathEl::LineTo(Point::new(14.0, 20.0)),
        PathEl::CurveTo(Point::new(14.0, 20.552285), Point::new(13.552285, 21.0), Point::new(13.0, 21.0)),
        PathEl::LineTo(Point::new(11.0, 21.0)),
        PathEl::CurveTo(Point::new(10.447715, 21.0), Point::new(10.0, 20.552285), Point::new(10.0, 20.0)),
        PathEl::LineTo(Point::new(10.0, 15.464)),
        PathEl::LineTo(Point::new(6.072, 17.732)),
        PathEl::CurveTo(Point::new(5.59372, 18.008129), Point::new(4.98215, 17.844268), Point::new(4.706, 17.366)),
        PathEl::LineTo(Point::new(3.706, 15.634)),
        PathEl::CurveTo(Point::new(3.429871, 15.15572), Point::new(3.593732, 14.54415), Point::new(4.072, 14.268)),
        PathEl::LineTo(Point::new(7.999, 12.0)),
        PathEl::LineTo(Point::new(4.072, 9.732)),
        PathEl::CurveTo(Point::new(3.593732, 9.45585), Point::new(3.429871, 8.84428), Point::new(3.706, 8.366)),
        PathEl::LineTo(Point::new(4.706, 6.634)),
        PathEl::CurveTo(Point::new(4.98215, 6.155732), Point::new(5.59372, 5.991871), Point::new(6.072, 6.268)),
        PathEl::LineTo(Point::new(10.0, 8.535)),
        PathEl::LineTo(Point::new(10.0, 4.0)),
        PathEl::CurveTo(Point::new(10.0, 3.447715), Point::new(10.447715, 3.0), Point::new(11.0, 3.0)),
        PathEl::LineTo(Point::new(13.0, 3.0)),
    ],
};

/// Tabler outline `minimize`.
#[rustfmt::skip]
pub const MINIMIZE: Icon = Icon {
    name: "minimize",
    els: &[
        PathEl::MoveTo(Point::new(15.0, 19.0)),
        PathEl::LineTo(Point::new(15.0, 17.0)),
        PathEl::CurveTo(Point::new(15.0, 15.895431), Point::new(15.895431, 15.0), Point::new(17.0, 15.0)),
        PathEl::LineTo(Point::new(19.0, 15.0)),
        PathEl::MoveTo(Point::new(15.0, 5.0)),
        PathEl::LineTo(Point::new(15.0, 7.0)),
        PathEl::CurveTo(Point::new(15.0, 8.104569), Point::new(15.895431, 9.0), Point::new(17.0, 9.0)),
        PathEl::LineTo(Point::new(19.0, 9.0)),
        PathEl::MoveTo(Point::new(5.0, 15.0)),
        PathEl::LineTo(Point::new(7.0, 15.0)),
        PathEl::CurveTo(Point::new(8.104569, 15.0), Point::new(9.0, 15.895431), Point::new(9.0, 17.0)),
        PathEl::LineTo(Point::new(9.0, 19.0)),
        PathEl::MoveTo(Point::new(5.0, 9.0)),
        PathEl::LineTo(Point::new(7.0, 9.0)),
        PathEl::CurveTo(Point::new(8.104569, 9.0), Point::new(9.0, 8.104569), Point::new(9.0, 7.0)),
        PathEl::LineTo(Point::new(9.0, 5.0)),
    ],
};

/// Tabler outline `numbers`.
#[rustfmt::skip]
pub const NUMBERS: Icon = Icon {
    name: "numbers",
    els: &[
        PathEl::MoveTo(Point::new(8.0, 10.0)),
        PathEl::LineTo(Point::new(8.0, 3.0)),
        PathEl::LineTo(Point::new(6.0, 5.0)),
        PathEl::MoveTo(Point::new(6.0, 16.0)),
        PathEl::CurveTo(Point::new(6.0, 14.895431), Point::new(6.895431, 14.0), Point::new(8.0, 14.0)),
        PathEl::CurveTo(Point::new(9.104569, 14.0), Point::new(10.0, 14.895431), Point::new(10.0, 16.0)),
        PathEl::CurveTo(Point::new(10.0, 16.591), Point::new(9.399, 17.46), Point::new(9.0, 18.0)),
        PathEl::LineTo(Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(10.0, 21.0)),
        PathEl::MoveTo(Point::new(15.0, 14.0)),
        PathEl::CurveTo(Point::new(15.0, 15.104569), Point::new(15.895431, 16.0), Point::new(17.0, 16.0)),
        PathEl::CurveTo(Point::new(18.104569, 16.0), Point::new(19.0, 15.104569), Point::new(19.0, 14.0)),
        PathEl::CurveTo(Point::new(19.0, 12.895431), Point::new(18.104569, 12.0), Point::new(17.0, 12.0)),
        PathEl::CurveTo(Point::new(18.104569, 12.0), Point::new(19.0, 11.104569), Point::new(19.0, 10.0)),
        PathEl::CurveTo(Point::new(19.0, 8.895431), Point::new(18.104569, 8.0), Point::new(17.0, 8.0)),
        PathEl::CurveTo(Point::new(15.895431, 8.0), Point::new(15.0, 8.895431), Point::new(15.0, 10.0)),
        PathEl::MoveTo(Point::new(6.5, 10.0)),
        PathEl::LineTo(Point::new(9.5, 10.0)),
    ],
};

/// Tabler outline `package`.
#[rustfmt::skip]
pub const PACKAGE: Icon = Icon {
    name: "package",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(20.0, 7.5)),
        PathEl::LineTo(Point::new(20.0, 16.5)),
        PathEl::LineTo(Point::new(12.0, 21.0)),
        PathEl::LineTo(Point::new(4.0, 16.5)),
        PathEl::LineTo(Point::new(4.0, 7.5)),
        PathEl::LineTo(Point::new(12.0, 3.0)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(20.0, 7.5)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(12.0, 21.0)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(4.0, 7.5)),
        PathEl::MoveTo(Point::new(16.0, 5.25)),
        PathEl::LineTo(Point::new(8.0, 9.75)),
    ],
};

/// Tabler outline `palette`.
#[rustfmt::skip]
pub const PALETTE: Icon = Icon {
    name: "palette",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(7.029437, 21.0), Point::new(3.0, 16.970563), Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 7.029437), Point::new(7.029437, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(16.97, 3.0), Point::new(21.0, 6.582), Point::new(21.0, 11.0)),
        PathEl::CurveTo(Point::new(21.0, 12.06), Point::new(20.526, 13.078), Point::new(19.682, 13.828)),
        PathEl::CurveTo(Point::new(18.838, 14.578), Point::new(17.693, 15.0), Point::new(16.5, 15.0)),
        PathEl::LineTo(Point::new(14.0, 15.0)),
        PathEl::CurveTo(Point::new(13.082019, 14.985208), Point::new(12.271867, 15.597315), Point::new(12.035307, 16.484415)),
        PathEl::CurveTo(Point::new(11.798747, 17.371515), Point::new(12.196544, 18.305742), Point::new(13.0, 18.75)),
        PathEl::CurveTo(Point::new(13.409385, 19.127756), Point::new(13.5326, 19.724352), Point::new(13.306363, 20.233384)),
        PathEl::CurveTo(Point::new(13.080127, 20.742415), Point::new(12.554726, 21.050737), Point::new(12.0, 21.0)),
        PathEl::MoveTo(Point::new(7.5, 10.5)),
        PathEl::CurveTo(Point::new(7.5, 11.052285), Point::new(7.947715, 11.5), Point::new(8.5, 11.5)),
        PathEl::CurveTo(Point::new(9.052285, 11.5), Point::new(9.5, 11.052285), Point::new(9.5, 10.5)),
        PathEl::CurveTo(Point::new(9.5, 9.947715), Point::new(9.052285, 9.5), Point::new(8.5, 9.5)),
        PathEl::CurveTo(Point::new(7.947715, 9.5), Point::new(7.5, 9.947715), Point::new(7.5, 10.5)),
        PathEl::MoveTo(Point::new(11.5, 7.5)),
        PathEl::CurveTo(Point::new(11.5, 8.052285), Point::new(11.947715, 8.5), Point::new(12.5, 8.5)),
        PathEl::CurveTo(Point::new(13.052285, 8.5), Point::new(13.5, 8.052285), Point::new(13.5, 7.5)),
        PathEl::CurveTo(Point::new(13.5, 6.947715), Point::new(13.052285, 6.5), Point::new(12.5, 6.5)),
        PathEl::CurveTo(Point::new(11.947715, 6.5), Point::new(11.5, 6.947715), Point::new(11.5, 7.5)),
        PathEl::MoveTo(Point::new(15.5, 10.5)),
        PathEl::CurveTo(Point::new(15.5, 11.052285), Point::new(15.947715, 11.5), Point::new(16.5, 11.5)),
        PathEl::CurveTo(Point::new(17.052285, 11.5), Point::new(17.5, 11.052285), Point::new(17.5, 10.5)),
        PathEl::CurveTo(Point::new(17.5, 9.947715), Point::new(17.052285, 9.5), Point::new(16.5, 9.5)),
        PathEl::CurveTo(Point::new(15.947715, 9.5), Point::new(15.5, 9.947715), Point::new(15.5, 10.5)),
    ],
};

/// Tabler outline `percentage`.
#[rustfmt::skip]
pub const PERCENTAGE: Icon = Icon {
    name: "percentage",
    els: &[
        PathEl::MoveTo(Point::new(16.0, 17.0)),
        PathEl::CurveTo(Point::new(16.0, 17.552285), Point::new(16.447715, 18.0), Point::new(17.0, 18.0)),
        PathEl::CurveTo(Point::new(17.552285, 18.0), Point::new(18.0, 17.552285), Point::new(18.0, 17.0)),
        PathEl::CurveTo(Point::new(18.0, 16.447715), Point::new(17.552285, 16.0), Point::new(17.0, 16.0)),
        PathEl::CurveTo(Point::new(16.447715, 16.0), Point::new(16.0, 16.447715), Point::new(16.0, 17.0)),
        PathEl::MoveTo(Point::new(6.0, 7.0)),
        PathEl::CurveTo(Point::new(6.0, 7.552285), Point::new(6.447715, 8.0), Point::new(7.0, 8.0)),
        PathEl::CurveTo(Point::new(7.552285, 8.0), Point::new(8.0, 7.552285), Point::new(8.0, 7.0)),
        PathEl::CurveTo(Point::new(8.0, 6.447715), Point::new(7.552285, 6.0), Point::new(7.0, 6.0)),
        PathEl::CurveTo(Point::new(6.447715, 6.0), Point::new(6.0, 6.447715), Point::new(6.0, 7.0)),
        PathEl::MoveTo(Point::new(6.0, 18.0)),
        PathEl::LineTo(Point::new(18.0, 6.0)),
    ],
};

/// Tabler outline `phone`.
#[rustfmt::skip]
pub const PHONE: Icon = Icon {
    name: "phone",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 4.0)),
        PathEl::LineTo(Point::new(9.0, 4.0)),
        PathEl::LineTo(Point::new(11.0, 9.0)),
        PathEl::LineTo(Point::new(8.5, 10.5)),
        PathEl::CurveTo(Point::new(9.570958, 12.671531), Point::new(11.328469, 14.429042), Point::new(13.5, 15.5)),
        PathEl::LineTo(Point::new(15.0, 13.0)),
        PathEl::LineTo(Point::new(20.0, 15.0)),
        PathEl::LineTo(Point::new(20.0, 19.0)),
        PathEl::CurveTo(Point::new(20.0, 20.104569), Point::new(19.104569, 21.0), Point::new(18.0, 21.0)),
        PathEl::CurveTo(Point::new(9.927649, 20.509439), Point::new(3.490561, 14.072351), Point::new(3.0, 6.0)),
        PathEl::CurveTo(Point::new(3.0, 4.895431), Point::new(3.895431, 4.0), Point::new(5.0, 4.0)),
    ],
};

/// Tabler outline `plane`.
#[rustfmt::skip]
pub const PLANE: Icon = Icon {
    name: "plane",
    els: &[
        PathEl::MoveTo(Point::new(16.0, 10.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
        PathEl::CurveTo(Point::new(21.104569, 10.0), Point::new(22.0, 10.895431), Point::new(22.0, 12.0)),
        PathEl::CurveTo(Point::new(22.0, 13.104569), Point::new(21.104569, 14.0), Point::new(20.0, 14.0)),
        PathEl::LineTo(Point::new(16.0, 14.0)),
        PathEl::LineTo(Point::new(12.0, 21.0)),
        PathEl::LineTo(Point::new(9.0, 21.0)),
        PathEl::LineTo(Point::new(11.0, 14.0)),
        PathEl::LineTo(Point::new(7.0, 14.0)),
        PathEl::LineTo(Point::new(5.0, 16.0)),
        PathEl::LineTo(Point::new(2.0, 16.0)),
        PathEl::LineTo(Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(2.0, 8.0)),
        PathEl::LineTo(Point::new(5.0, 8.0)),
        PathEl::LineTo(Point::new(7.0, 10.0)),
        PathEl::LineTo(Point::new(11.0, 10.0)),
        PathEl::LineTo(Point::new(9.0, 3.0)),
        PathEl::LineTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(16.0, 10.0)),
    ],
};

/// Tabler outline `player-pause`.
#[rustfmt::skip]
pub const PLAYER_PAUSE: Icon = Icon {
    name: "player-pause",
    els: &[
        PathEl::MoveTo(Point::new(6.0, 6.0)),
        PathEl::CurveTo(Point::new(6.0, 5.447715), Point::new(6.447715, 5.0), Point::new(7.0, 5.0)),
        PathEl::LineTo(Point::new(9.0, 5.0)),
        PathEl::CurveTo(Point::new(9.552285, 5.0), Point::new(10.0, 5.447715), Point::new(10.0, 6.0)),
        PathEl::LineTo(Point::new(10.0, 18.0)),
        PathEl::CurveTo(Point::new(10.0, 18.552285), Point::new(9.552285, 19.0), Point::new(9.0, 19.0)),
        PathEl::LineTo(Point::new(7.0, 19.0)),
        PathEl::CurveTo(Point::new(6.447715, 19.0), Point::new(6.0, 18.552285), Point::new(6.0, 18.0)),
        PathEl::LineTo(Point::new(6.0, 6.0)),
        PathEl::MoveTo(Point::new(14.0, 6.0)),
        PathEl::CurveTo(Point::new(14.0, 5.447715), Point::new(14.447715, 5.0), Point::new(15.0, 5.0)),
        PathEl::LineTo(Point::new(17.0, 5.0)),
        PathEl::CurveTo(Point::new(17.552285, 5.0), Point::new(18.0, 5.447715), Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
        PathEl::CurveTo(Point::new(18.0, 18.552285), Point::new(17.552285, 19.0), Point::new(17.0, 19.0)),
        PathEl::LineTo(Point::new(15.0, 19.0)),
        PathEl::CurveTo(Point::new(14.447715, 19.0), Point::new(14.0, 18.552285), Point::new(14.0, 18.0)),
        PathEl::LineTo(Point::new(14.0, 6.0)),
    ],
};

/// Tabler outline `player-play`.
#[rustfmt::skip]
pub const PLAYER_PLAY: Icon = Icon {
    name: "player-play",
    els: &[
        PathEl::MoveTo(Point::new(7.0, 4.0)),
        PathEl::LineTo(Point::new(7.0, 20.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
        PathEl::LineTo(Point::new(7.0, 4.0)),
    ],
};

/// Tabler outline `player-stop`.
#[rustfmt::skip]
pub const PLAYER_STOP: Icon = Icon {
    name: "player-stop",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 7.0)),
        PathEl::CurveTo(Point::new(5.0, 5.895431), Point::new(5.895431, 5.0), Point::new(7.0, 5.0)),
        PathEl::LineTo(Point::new(17.0, 5.0)),
        PathEl::CurveTo(Point::new(18.104569, 5.0), Point::new(19.0, 5.895431), Point::new(19.0, 7.0)),
        PathEl::LineTo(Point::new(19.0, 17.0)),
        PathEl::CurveTo(Point::new(19.0, 18.104569), Point::new(18.104569, 19.0), Point::new(17.0, 19.0)),
        PathEl::LineTo(Point::new(7.0, 19.0)),
        PathEl::CurveTo(Point::new(5.895431, 19.0), Point::new(5.0, 18.104569), Point::new(5.0, 17.0)),
        PathEl::LineTo(Point::new(5.0, 7.0)),
    ],
};

/// Tabler outline `question-mark`.
#[rustfmt::skip]
pub const QUESTION_MARK: Icon = Icon {
    name: "question-mark",
    els: &[
        PathEl::MoveTo(Point::new(8.0, 8.0)),
        PathEl::CurveTo(Point::new(8.0, 6.343146), Point::new(9.567003, 5.0), Point::new(11.5, 5.0)),
        PathEl::LineTo(Point::new(12.5, 5.0)),
        PathEl::CurveTo(Point::new(14.432997, 5.0), Point::new(16.0, 6.343146), Point::new(16.0, 8.0)),
        PathEl::CurveTo(Point::new(16.075646, 9.333762), Point::new(15.260259, 10.556842), Point::new(14.0, 11.0)),
        PathEl::CurveTo(Point::new(12.739741, 11.590878), Point::new(11.924354, 13.221651), Point::new(12.0, 15.0)),
        PathEl::MoveTo(Point::new(12.0, 19.0)),
        PathEl::LineTo(Point::new(12.0, 19.01)),
    ],
};

/// Tabler outline `refresh`.
#[rustfmt::skip]
pub const REFRESH: Icon = Icon {
    name: "refresh",
    els: &[
        PathEl::MoveTo(Point::new(20.0, 11.0)),
        PathEl::CurveTo(Point::new(19.497276, 7.382537), Point::new(16.635869, 4.548933), Point::new(13.013671, 4.081553)),
        PathEl::CurveTo(Point::new(9.391472, 3.614172), Point::new(5.904508, 5.628632), Point::new(4.5, 9.0)),
        PathEl::MoveTo(Point::new(4.0, 5.0)),
        PathEl::LineTo(Point::new(4.0, 9.0)),
        PathEl::LineTo(Point::new(8.0, 9.0)),
        PathEl::MoveTo(Point::new(4.0, 13.0)),
        PathEl::CurveTo(Point::new(4.502724, 16.617463), Point::new(7.364131, 19.451067), Point::new(10.986329, 19.918447)),
        PathEl::CurveTo(Point::new(14.608528, 20.385828), Point::new(18.095492, 18.371368), Point::new(19.5, 15.0)),
        PathEl::MoveTo(Point::new(20.0, 19.0)),
        PathEl::LineTo(Point::new(20.0, 15.0)),
        PathEl::LineTo(Point::new(16.0, 15.0)),
    ],
};

/// Tabler outline `row-insert-bottom`.
#[rustfmt::skip]
pub const ROW_INSERT_BOTTOM: Icon = Icon {
    name: "row-insert-bottom",
    els: &[
        PathEl::MoveTo(Point::new(20.0, 6.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
        PathEl::CurveTo(Point::new(20.0, 10.552285), Point::new(19.552285, 11.0), Point::new(19.0, 11.0)),
        PathEl::LineTo(Point::new(5.0, 11.0)),
        PathEl::CurveTo(Point::new(4.447715, 11.0), Point::new(4.0, 10.552285), Point::new(4.0, 10.0)),
        PathEl::LineTo(Point::new(4.0, 6.0)),
        PathEl::CurveTo(Point::new(4.0, 5.447715), Point::new(4.447715, 5.0), Point::new(5.0, 5.0)),
        PathEl::LineTo(Point::new(19.0, 5.0)),
        PathEl::CurveTo(Point::new(19.552285, 5.0), Point::new(20.0, 5.447715), Point::new(20.0, 6.0)),
        PathEl::MoveTo(Point::new(12.0, 15.0)),
        PathEl::LineTo(Point::new(12.0, 19.0)),
        PathEl::MoveTo(Point::new(14.0, 17.0)),
        PathEl::LineTo(Point::new(10.0, 17.0)),
    ],
};

/// Tabler outline `ruler`.
#[rustfmt::skip]
pub const RULER: Icon = Icon {
    name: "ruler",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 4.0)),
        PathEl::LineTo(Point::new(19.0, 4.0)),
        PathEl::CurveTo(Point::new(19.552285, 4.0), Point::new(20.0, 4.447715), Point::new(20.0, 5.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
        PathEl::CurveTo(Point::new(20.0, 10.552285), Point::new(19.552285, 11.0), Point::new(19.0, 11.0)),
        PathEl::LineTo(Point::new(12.0, 11.0)),
        PathEl::CurveTo(Point::new(11.447715, 11.0), Point::new(11.0, 11.447715), Point::new(11.0, 12.0)),
        PathEl::LineTo(Point::new(11.0, 19.0)),
        PathEl::CurveTo(Point::new(11.0, 19.552285), Point::new(10.552285, 20.0), Point::new(10.0, 20.0)),
        PathEl::LineTo(Point::new(5.0, 20.0)),
        PathEl::CurveTo(Point::new(4.447715, 20.0), Point::new(4.0, 19.552285), Point::new(4.0, 19.0)),
        PathEl::LineTo(Point::new(4.0, 5.0)),
        PathEl::CurveTo(Point::new(4.0, 4.447715), Point::new(4.447715, 4.0), Point::new(5.0, 4.0)),
        PathEl::MoveTo(Point::new(4.0, 8.0)),
        PathEl::LineTo(Point::new(6.0, 8.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(7.0, 12.0)),
        PathEl::MoveTo(Point::new(4.0, 16.0)),
        PathEl::LineTo(Point::new(6.0, 16.0)),
        PathEl::MoveTo(Point::new(8.0, 4.0)),
        PathEl::LineTo(Point::new(8.0, 6.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 7.0)),
        PathEl::MoveTo(Point::new(16.0, 4.0)),
        PathEl::LineTo(Point::new(16.0, 6.0)),
    ],
};

/// Tabler outline `schema`.
#[rustfmt::skip]
pub const SCHEMA: Icon = Icon {
    name: "schema",
    els: &[
        PathEl::MoveTo(Point::new(5.0, 2.0)),
        PathEl::LineTo(Point::new(10.0, 2.0)),
        PathEl::LineTo(Point::new(10.0, 6.0)),
        PathEl::LineTo(Point::new(5.0, 6.0)),
        PathEl::LineTo(Point::new(5.0, 2.0)),
        PathEl::MoveTo(Point::new(15.0, 10.0)),
        PathEl::LineTo(Point::new(20.0, 10.0)),
        PathEl::LineTo(Point::new(20.0, 14.0)),
        PathEl::LineTo(Point::new(15.0, 14.0)),
        PathEl::LineTo(Point::new(15.0, 10.0)),
        PathEl::MoveTo(Point::new(5.0, 18.0)),
        PathEl::LineTo(Point::new(10.0, 18.0)),
        PathEl::LineTo(Point::new(10.0, 22.0)),
        PathEl::LineTo(Point::new(5.0, 22.0)),
        PathEl::LineTo(Point::new(5.0, 18.0)),
        PathEl::MoveTo(Point::new(5.0, 10.0)),
        PathEl::LineTo(Point::new(10.0, 10.0)),
        PathEl::LineTo(Point::new(10.0, 14.0)),
        PathEl::LineTo(Point::new(5.0, 14.0)),
        PathEl::LineTo(Point::new(5.0, 10.0)),
        PathEl::MoveTo(Point::new(10.0, 12.0)),
        PathEl::LineTo(Point::new(15.0, 12.0)),
        PathEl::MoveTo(Point::new(7.5, 6.0)),
        PathEl::LineTo(Point::new(7.5, 10.0)),
        PathEl::MoveTo(Point::new(7.5, 14.0)),
        PathEl::LineTo(Point::new(7.5, 18.0)),
    ],
};

/// Tabler outline `school`.
#[rustfmt::skip]
pub const SCHOOL: Icon = Icon {
    name: "school",
    els: &[
        PathEl::MoveTo(Point::new(22.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 5.0)),
        PathEl::LineTo(Point::new(2.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 13.0)),
        PathEl::LineTo(Point::new(22.0, 9.0)),
        PathEl::LineTo(Point::new(22.0, 15.0)),
        PathEl::MoveTo(Point::new(6.0, 10.6)),
        PathEl::LineTo(Point::new(6.0, 16.0)),
        PathEl::CurveTo(Point::new(6.0, 17.656854), Point::new(8.686292, 19.0), Point::new(12.0, 19.0)),
        PathEl::CurveTo(Point::new(15.313708, 19.0), Point::new(18.0, 17.656854), Point::new(18.0, 16.0)),
        PathEl::LineTo(Point::new(18.0, 10.6)),
    ],
};

/// Tabler outline `search`.
#[rustfmt::skip]
pub const SEARCH: Icon = Icon {
    name: "search",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 10.0)),
        PathEl::CurveTo(Point::new(3.0, 13.865993), Point::new(6.134007, 17.0), Point::new(10.0, 17.0)),
        PathEl::CurveTo(Point::new(13.865993, 17.0), Point::new(17.0, 13.865993), Point::new(17.0, 10.0)),
        PathEl::CurveTo(Point::new(17.0, 6.134007), Point::new(13.865993, 3.0), Point::new(10.0, 3.0)),
        PathEl::CurveTo(Point::new(6.134007, 3.0), Point::new(3.0, 6.134007), Point::new(3.0, 10.0)),
        PathEl::MoveTo(Point::new(21.0, 21.0)),
        PathEl::LineTo(Point::new(15.0, 15.0)),
    ],
};

/// Tabler outline `settings`.
#[rustfmt::skip]
pub const SETTINGS: Icon = Icon {
    name: "settings",
    els: &[
        PathEl::MoveTo(Point::new(10.325, 4.317)),
        PathEl::CurveTo(Point::new(10.751, 2.561), Point::new(13.249, 2.561), Point::new(13.675, 4.317)),
        PathEl::CurveTo(Point::new(13.804643, 4.852059), Point::new(14.182034, 5.293024), Point::new(14.690652, 5.503746)),
        PathEl::CurveTo(Point::new(15.199269, 5.714467), Point::new(15.777941, 5.669601), Point::new(16.248, 5.383)),
        PathEl::CurveTo(Point::new(17.791, 4.443), Point::new(19.558, 6.209), Point::new(18.618, 7.753)),
        PathEl::CurveTo(Point::new(18.331812, 8.222854), Point::new(18.287055, 8.801081), Point::new(18.497528, 9.309379)),
        PathEl::CurveTo(Point::new(18.708001, 9.817677), Point::new(19.148429, 10.195001), Point::new(19.683, 10.325)),
        PathEl::CurveTo(Point::new(21.439, 10.751), Point::new(21.439, 13.249), Point::new(19.683, 13.675)),
        PathEl::CurveTo(Point::new(19.147941, 13.804643), Point::new(18.706976, 14.182034), Point::new(18.496254, 14.690652)),
        PathEl::CurveTo(Point::new(18.285533, 15.199269), Point::new(18.330399, 15.777941), Point::new(18.617, 16.248)),
        PathEl::CurveTo(Point::new(19.557, 17.791), Point::new(17.791, 19.558), Point::new(16.247, 18.618)),
        PathEl::CurveTo(Point::new(15.777146, 18.331812), Point::new(15.198919, 18.287055), Point::new(14.690621, 18.497528)),
        PathEl::CurveTo(Point::new(14.182323, 18.708001), Point::new(13.804999, 19.148429), Point::new(13.675, 19.683)),
        PathEl::CurveTo(Point::new(13.249, 21.439), Point::new(10.751, 21.439), Point::new(10.325, 19.683)),
        PathEl::CurveTo(Point::new(10.195357, 19.147941), Point::new(9.817966, 18.706976), Point::new(9.309348, 18.496254)),
        PathEl::CurveTo(Point::new(8.800731, 18.285533), Point::new(8.222059, 18.330399), Point::new(7.752, 18.617)),
        PathEl::CurveTo(Point::new(6.209, 19.557), Point::new(4.442, 17.791), Point::new(5.382, 16.247)),
        PathEl::CurveTo(Point::new(5.668188, 15.777146), Point::new(5.712945, 15.198919), Point::new(5.502472, 14.690621)),
        PathEl::CurveTo(Point::new(5.291999, 14.182323), Point::new(4.851571, 13.804999), Point::new(4.317, 13.675)),
        PathEl::CurveTo(Point::new(2.561, 13.249), Point::new(2.561, 10.751), Point::new(4.317, 10.325)),
        PathEl::CurveTo(Point::new(4.852059, 10.195357), Point::new(5.293024, 9.817966), Point::new(5.503746, 9.309348)),
        PathEl::CurveTo(Point::new(5.714467, 8.800731), Point::new(5.669601, 8.222059), Point::new(5.383, 7.752)),
        PathEl::CurveTo(Point::new(4.443, 6.209), Point::new(6.209, 4.442), Point::new(7.753, 5.382)),
        PathEl::CurveTo(Point::new(8.753, 5.99), Point::new(10.049, 5.452), Point::new(10.325, 4.317)),
        PathEl::MoveTo(Point::new(9.0, 12.0)),
        PathEl::CurveTo(Point::new(9.0, 13.656854), Point::new(10.343146, 15.0), Point::new(12.0, 15.0)),
        PathEl::CurveTo(Point::new(13.656854, 15.0), Point::new(15.0, 13.656854), Point::new(15.0, 12.0)),
        PathEl::CurveTo(Point::new(15.0, 10.343146), Point::new(13.656854, 9.0), Point::new(12.0, 9.0)),
        PathEl::CurveTo(Point::new(10.343146, 9.0), Point::new(9.0, 10.343146), Point::new(9.0, 12.0)),
    ],
};

/// Tabler outline `shield-lock`.
#[rustfmt::skip]
pub const SHIELD_LOCK: Icon = Icon {
    name: "shield-lock",
    els: &[
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(14.335831, 5.066575), Point::new(17.384472, 6.142566), Point::new(20.5, 6.0)),
        PathEl::CurveTo(Point::new(21.416445, 9.11753), Point::new(21.02942, 12.473444), Point::new(19.427405, 15.300529)),
        PathEl::CurveTo(Point::new(17.825389, 18.127615), Point::new(15.145356, 20.184157), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(8.854644, 20.184157), Point::new(6.174611, 18.127615), Point::new(4.572595, 15.300529)),
        PathEl::CurveTo(Point::new(2.97058, 12.473444), Point::new(2.583555, 9.11753), Point::new(3.5, 6.0)),
        PathEl::CurveTo(Point::new(6.615528, 6.142566), Point::new(9.664169, 5.066575), Point::new(12.0, 3.0)),
        PathEl::MoveTo(Point::new(11.0, 11.0)),
        PathEl::CurveTo(Point::new(11.0, 11.552285), Point::new(11.447715, 12.0), Point::new(12.0, 12.0)),
        PathEl::CurveTo(Point::new(12.552285, 12.0), Point::new(13.0, 11.552285), Point::new(13.0, 11.0)),
        PathEl::CurveTo(Point::new(13.0, 10.447715), Point::new(12.552285, 10.0), Point::new(12.0, 10.0)),
        PathEl::CurveTo(Point::new(11.447715, 10.0), Point::new(11.0, 10.447715), Point::new(11.0, 11.0)),
        PathEl::MoveTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(12.0, 14.5)),
    ],
};

/// Tabler outline `ship`.
#[rustfmt::skip]
pub const SHIP: Icon = Icon {
    name: "ship",
    els: &[
        PathEl::MoveTo(Point::new(2.0, 20.0)),
        PathEl::CurveTo(Point::new(2.461176, 20.642508), Point::new(3.209288, 21.016564), Point::new(4.0, 21.0)),
        PathEl::CurveTo(Point::new(4.790712, 21.016564), Point::new(5.538824, 20.642508), Point::new(6.0, 20.0)),
        PathEl::CurveTo(Point::new(6.461176, 19.357492), Point::new(7.209288, 18.983436), Point::new(8.0, 19.0)),
        PathEl::CurveTo(Point::new(8.790712, 18.983436), Point::new(9.538824, 19.357492), Point::new(10.0, 20.0)),
        PathEl::CurveTo(Point::new(10.461176, 20.642508), Point::new(11.209288, 21.016564), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(12.790712, 21.016564), Point::new(13.538824, 20.642508), Point::new(14.0, 20.0)),
        PathEl::CurveTo(Point::new(14.461176, 19.357492), Point::new(15.209288, 18.983436), Point::new(16.0, 19.0)),
        PathEl::CurveTo(Point::new(16.790712, 18.983436), Point::new(17.538824, 19.357492), Point::new(18.0, 20.0)),
        PathEl::CurveTo(Point::new(18.461176, 20.642508), Point::new(19.209288, 21.016564), Point::new(20.0, 21.0)),
        PathEl::CurveTo(Point::new(20.790712, 21.016564), Point::new(21.538824, 20.642508), Point::new(22.0, 20.0)),
        PathEl::MoveTo(Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(3.0, 13.0)),
        PathEl::LineTo(Point::new(21.0, 13.0)),
        PathEl::LineTo(Point::new(19.0, 17.0)),
        PathEl::MoveTo(Point::new(5.0, 13.0)),
        PathEl::LineTo(Point::new(5.0, 7.0)),
        PathEl::LineTo(Point::new(13.0, 7.0)),
        PathEl::LineTo(Point::new(17.0, 13.0)),
        PathEl::MoveTo(Point::new(7.0, 7.0)),
        PathEl::LineTo(Point::new(7.0, 3.0)),
        PathEl::LineTo(Point::new(6.0, 3.0)),
    ],
};

/// Tabler outline `sort-ascending`.
#[rustfmt::skip]
pub const SORT_ASCENDING: Icon = Icon {
    name: "sort-ascending",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::LineTo(Point::new(11.0, 6.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(11.0, 12.0)),
        PathEl::MoveTo(Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(13.0, 18.0)),
        PathEl::MoveTo(Point::new(15.0, 9.0)),
        PathEl::LineTo(Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(21.0, 9.0)),
        PathEl::MoveTo(Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
    ],
};

/// Tabler outline `sort-descending`.
#[rustfmt::skip]
pub const SORT_DESCENDING: Icon = Icon {
    name: "sort-descending",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 6.0)),
        PathEl::LineTo(Point::new(13.0, 6.0)),
        PathEl::MoveTo(Point::new(4.0, 12.0)),
        PathEl::LineTo(Point::new(11.0, 12.0)),
        PathEl::MoveTo(Point::new(4.0, 18.0)),
        PathEl::LineTo(Point::new(11.0, 18.0)),
        PathEl::MoveTo(Point::new(15.0, 15.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
        PathEl::LineTo(Point::new(21.0, 15.0)),
        PathEl::MoveTo(Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
    ],
};

/// Tabler outline `stethoscope`.
#[rustfmt::skip]
pub const STETHOSCOPE: Icon = Icon {
    name: "stethoscope",
    els: &[
        PathEl::MoveTo(Point::new(6.0, 4.0)),
        PathEl::LineTo(Point::new(5.0, 4.0)),
        PathEl::CurveTo(Point::new(3.895431, 4.0), Point::new(3.0, 4.895431), Point::new(3.0, 6.0)),
        PathEl::LineTo(Point::new(3.0, 9.5)),
        PathEl::CurveTo(Point::new(3.0, 12.537566), Point::new(5.462434, 15.0), Point::new(8.5, 15.0)),
        PathEl::CurveTo(Point::new(11.537566, 15.0), Point::new(14.0, 12.537566), Point::new(14.0, 9.5)),
        PathEl::LineTo(Point::new(14.0, 6.0)),
        PathEl::CurveTo(Point::new(14.0, 4.895431), Point::new(13.104569, 4.0), Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(11.0, 4.0)),
        PathEl::MoveTo(Point::new(8.0, 15.0)),
        PathEl::CurveTo(Point::new(8.0, 18.313708), Point::new(10.686292, 21.0), Point::new(14.0, 21.0)),
        PathEl::CurveTo(Point::new(17.313708, 21.0), Point::new(20.0, 18.313708), Point::new(20.0, 15.0)),
        PathEl::LineTo(Point::new(20.0, 12.0)),
        PathEl::MoveTo(Point::new(11.0, 3.0)),
        PathEl::LineTo(Point::new(11.0, 5.0)),
        PathEl::MoveTo(Point::new(6.0, 3.0)),
        PathEl::LineTo(Point::new(6.0, 5.0)),
        PathEl::MoveTo(Point::new(18.0, 10.0)),
        PathEl::CurveTo(Point::new(18.0, 11.104569), Point::new(18.895431, 12.0), Point::new(20.0, 12.0)),
        PathEl::CurveTo(Point::new(21.104569, 12.0), Point::new(22.0, 11.104569), Point::new(22.0, 10.0)),
        PathEl::CurveTo(Point::new(22.0, 8.895431), Point::new(21.104569, 8.0), Point::new(20.0, 8.0)),
        PathEl::CurveTo(Point::new(18.895431, 8.0), Point::new(18.0, 8.895431), Point::new(18.0, 10.0)),
    ],
};

/// Tabler outline `sum`.
#[rustfmt::skip]
pub const SUM: Icon = Icon {
    name: "sum",
    els: &[
        PathEl::MoveTo(Point::new(18.0, 16.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
        PathEl::CurveTo(Point::new(18.0, 18.552285), Point::new(17.552285, 19.0), Point::new(17.0, 19.0)),
        PathEl::LineTo(Point::new(6.0, 19.0)),
        PathEl::LineTo(Point::new(12.0, 12.0)),
        PathEl::LineTo(Point::new(6.0, 5.0)),
        PathEl::LineTo(Point::new(17.0, 5.0)),
        PathEl::CurveTo(Point::new(17.552285, 5.0), Point::new(18.0, 5.447715), Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(18.0, 8.0)),
    ],
};

/// Tabler outline `table`.
#[rustfmt::skip]
pub const TABLE: Icon = Icon {
    name: "table",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 5.0)),
        PathEl::CurveTo(Point::new(3.0, 3.895431), Point::new(3.895431, 3.0), Point::new(5.0, 3.0)),
        PathEl::LineTo(Point::new(19.0, 3.0)),
        PathEl::CurveTo(Point::new(20.104569, 3.0), Point::new(21.0, 3.895431), Point::new(21.0, 5.0)),
        PathEl::LineTo(Point::new(21.0, 19.0)),
        PathEl::CurveTo(Point::new(21.0, 20.104569), Point::new(20.104569, 21.0), Point::new(19.0, 21.0)),
        PathEl::LineTo(Point::new(5.0, 21.0)),
        PathEl::CurveTo(Point::new(3.895431, 21.0), Point::new(3.0, 20.104569), Point::new(3.0, 19.0)),
        PathEl::LineTo(Point::new(3.0, 5.0)),
        PathEl::MoveTo(Point::new(3.0, 10.0)),
        PathEl::LineTo(Point::new(21.0, 10.0)),
        PathEl::MoveTo(Point::new(10.0, 3.0)),
        PathEl::LineTo(Point::new(10.0, 21.0)),
    ],
};

/// Tabler outline `tag`.
#[rustfmt::skip]
pub const TAG: Icon = Icon {
    name: "tag",
    els: &[
        PathEl::MoveTo(Point::new(6.5, 7.5)),
        PathEl::CurveTo(Point::new(6.5, 8.052285), Point::new(6.947715, 8.5), Point::new(7.5, 8.5)),
        PathEl::CurveTo(Point::new(8.052285, 8.5), Point::new(8.5, 8.052285), Point::new(8.5, 7.5)),
        PathEl::CurveTo(Point::new(8.5, 6.947715), Point::new(8.052285, 6.5), Point::new(7.5, 6.5)),
        PathEl::CurveTo(Point::new(6.947715, 6.5), Point::new(6.5, 6.947715), Point::new(6.5, 7.5)),
        PathEl::MoveTo(Point::new(3.0, 6.0)),
        PathEl::LineTo(Point::new(3.0, 11.172)),
        PathEl::CurveTo(Point::new(3.000113, 11.70239), Point::new(3.210901, 12.211015), Point::new(3.586, 12.586)),
        PathEl::LineTo(Point::new(11.296, 20.296)),
        PathEl::CurveTo(Point::new(12.237134, 21.236994), Point::new(13.762866, 21.236994), Point::new(14.704, 20.296)),
        PathEl::LineTo(Point::new(20.296, 14.704)),
        PathEl::CurveTo(Point::new(21.236994, 13.762866), Point::new(21.236994, 12.237134), Point::new(20.296, 11.296)),
        PathEl::LineTo(Point::new(12.586, 3.586)),
        PathEl::CurveTo(Point::new(12.211015, 3.210901), Point::new(11.70239, 3.000113), Point::new(11.172, 3.0)),
        PathEl::LineTo(Point::new(6.0, 3.0)),
        PathEl::CurveTo(Point::new(4.343146, 3.0), Point::new(3.0, 4.343146), Point::new(3.0, 6.0)),
    ],
};

/// Tabler outline `toggle-left`.
#[rustfmt::skip]
pub const TOGGLE_LEFT: Icon = Icon {
    name: "toggle-left",
    els: &[
        PathEl::MoveTo(Point::new(6.0, 12.0)),
        PathEl::CurveTo(Point::new(6.0, 13.104569), Point::new(6.895431, 14.0), Point::new(8.0, 14.0)),
        PathEl::CurveTo(Point::new(9.104569, 14.0), Point::new(10.0, 13.104569), Point::new(10.0, 12.0)),
        PathEl::CurveTo(Point::new(10.0, 10.895431), Point::new(9.104569, 10.0), Point::new(8.0, 10.0)),
        PathEl::CurveTo(Point::new(6.895431, 10.0), Point::new(6.0, 10.895431), Point::new(6.0, 12.0)),
        PathEl::MoveTo(Point::new(2.0, 12.0)),
        PathEl::CurveTo(Point::new(2.0, 8.686292), Point::new(4.686292, 6.0), Point::new(8.0, 6.0)),
        PathEl::LineTo(Point::new(16.0, 6.0)),
        PathEl::CurveTo(Point::new(19.313708, 6.0), Point::new(22.0, 8.686292), Point::new(22.0, 12.0)),
        PathEl::CurveTo(Point::new(22.0, 15.313708), Point::new(19.313708, 18.0), Point::new(16.0, 18.0)),
        PathEl::LineTo(Point::new(8.0, 18.0)),
        PathEl::CurveTo(Point::new(4.686292, 18.0), Point::new(2.0, 15.313708), Point::new(2.0, 12.0)),
    ],
};

/// Tabler outline `transform`.
#[rustfmt::skip]
pub const TRANSFORM: Icon = Icon {
    name: "transform",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 6.0)),
        PathEl::CurveTo(Point::new(3.0, 7.656854), Point::new(4.343146, 9.0), Point::new(6.0, 9.0)),
        PathEl::CurveTo(Point::new(7.656854, 9.0), Point::new(9.0, 7.656854), Point::new(9.0, 6.0)),
        PathEl::CurveTo(Point::new(9.0, 4.343146), Point::new(7.656854, 3.0), Point::new(6.0, 3.0)),
        PathEl::CurveTo(Point::new(4.343146, 3.0), Point::new(3.0, 4.343146), Point::new(3.0, 6.0)),
        PathEl::MoveTo(Point::new(21.0, 11.0)),
        PathEl::LineTo(Point::new(21.0, 8.0)),
        PathEl::CurveTo(Point::new(21.0, 6.895431), Point::new(20.104569, 6.0), Point::new(19.0, 6.0)),
        PathEl::LineTo(Point::new(13.0, 6.0)),
        PathEl::LineTo(Point::new(16.0, 9.0)),
        PathEl::MoveTo(Point::new(16.0, 3.0)),
        PathEl::LineTo(Point::new(13.0, 6.0)),
        PathEl::MoveTo(Point::new(3.0, 13.0)),
        PathEl::LineTo(Point::new(3.0, 16.0)),
        PathEl::CurveTo(Point::new(3.0, 17.104569), Point::new(3.895431, 18.0), Point::new(5.0, 18.0)),
        PathEl::LineTo(Point::new(11.0, 18.0)),
        PathEl::LineTo(Point::new(8.0, 15.0)),
        PathEl::MoveTo(Point::new(8.0, 21.0)),
        PathEl::LineTo(Point::new(11.0, 18.0)),
        PathEl::MoveTo(Point::new(15.0, 18.0)),
        PathEl::CurveTo(Point::new(15.0, 19.656854), Point::new(16.343146, 21.0), Point::new(18.0, 21.0)),
        PathEl::CurveTo(Point::new(19.656854, 21.0), Point::new(21.0, 19.656854), Point::new(21.0, 18.0)),
        PathEl::CurveTo(Point::new(21.0, 16.343146), Point::new(19.656854, 15.0), Point::new(18.0, 15.0)),
        PathEl::CurveTo(Point::new(16.343146, 15.0), Point::new(15.0, 16.343146), Point::new(15.0, 18.0)),
    ],
};

/// Tabler outline `trash`.
#[rustfmt::skip]
pub const TRASH: Icon = Icon {
    name: "trash",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 7.0)),
        PathEl::LineTo(Point::new(20.0, 7.0)),
        PathEl::MoveTo(Point::new(10.0, 11.0)),
        PathEl::LineTo(Point::new(10.0, 17.0)),
        PathEl::MoveTo(Point::new(14.0, 11.0)),
        PathEl::LineTo(Point::new(14.0, 17.0)),
        PathEl::MoveTo(Point::new(5.0, 7.0)),
        PathEl::LineTo(Point::new(6.0, 19.0)),
        PathEl::CurveTo(Point::new(6.0, 20.104569), Point::new(6.895431, 21.0), Point::new(8.0, 21.0)),
        PathEl::LineTo(Point::new(16.0, 21.0)),
        PathEl::CurveTo(Point::new(17.104569, 21.0), Point::new(18.0, 20.104569), Point::new(18.0, 19.0)),
        PathEl::LineTo(Point::new(19.0, 7.0)),
        PathEl::MoveTo(Point::new(9.0, 7.0)),
        PathEl::LineTo(Point::new(9.0, 4.0)),
        PathEl::CurveTo(Point::new(9.0, 3.447715), Point::new(9.447715, 3.0), Point::new(10.0, 3.0)),
        PathEl::LineTo(Point::new(14.0, 3.0)),
        PathEl::CurveTo(Point::new(14.552285, 3.0), Point::new(15.0, 3.447715), Point::new(15.0, 4.0)),
        PathEl::LineTo(Point::new(15.0, 7.0)),
    ],
};

/// Tabler outline `unlink`.
#[rustfmt::skip]
pub const UNLINK: Icon = Icon {
    name: "unlink",
    els: &[
        PathEl::MoveTo(Point::new(17.0, 22.0)),
        PathEl::LineTo(Point::new(17.0, 20.0)),
        PathEl::MoveTo(Point::new(9.0, 15.0)),
        PathEl::LineTo(Point::new(15.0, 9.0)),
        PathEl::MoveTo(Point::new(11.0, 6.0)),
        PathEl::LineTo(Point::new(11.463, 5.464)),
        PathEl::CurveTo(Point::new(13.415879, 3.511397), Point::new(16.581897, 3.511621), Point::new(18.5345, 5.4645)),
        PathEl::CurveTo(Point::new(20.487103, 7.417379), Point::new(20.486879, 10.583397), Point::new(18.534, 12.536)),
        PathEl::LineTo(Point::new(18.0, 13.0)),
        PathEl::MoveTo(Point::new(13.0, 18.0)),
        PathEl::LineTo(Point::new(12.603, 18.534)),
        PathEl::CurveTo(Point::new(10.628512, 20.486504), Point::new(7.450488, 20.486504), Point::new(5.476, 18.534)),
        PathEl::CurveTo(Point::new(4.531418, 17.600009), Point::new(3.999858, 16.326873), Point::new(3.999858, 14.9985)),
        PathEl::CurveTo(Point::new(3.999858, 13.670127), Point::new(4.531418, 12.396991), Point::new(5.476, 11.463)),
        PathEl::LineTo(Point::new(6.0, 11.0)),
        PathEl::MoveTo(Point::new(20.0, 17.0)),
        PathEl::LineTo(Point::new(22.0, 17.0)),
        PathEl::MoveTo(Point::new(2.0, 7.0)),
        PathEl::LineTo(Point::new(4.0, 7.0)),
        PathEl::MoveTo(Point::new(7.0, 2.0)),
        PathEl::LineTo(Point::new(7.0, 4.0)),
    ],
};

/// Tabler outline `upload`.
#[rustfmt::skip]
pub const UPLOAD: Icon = Icon {
    name: "upload",
    els: &[
        PathEl::MoveTo(Point::new(4.0, 17.0)),
        PathEl::LineTo(Point::new(4.0, 19.0)),
        PathEl::CurveTo(Point::new(4.0, 20.104569), Point::new(4.895431, 21.0), Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(18.0, 21.0)),
        PathEl::CurveTo(Point::new(19.104569, 21.0), Point::new(20.0, 20.104569), Point::new(20.0, 19.0)),
        PathEl::LineTo(Point::new(20.0, 17.0)),
        PathEl::MoveTo(Point::new(7.0, 9.0)),
        PathEl::LineTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(17.0, 9.0)),
        PathEl::MoveTo(Point::new(12.0, 4.0)),
        PathEl::LineTo(Point::new(12.0, 16.0)),
    ],
};

/// Tabler outline `user`.
#[rustfmt::skip]
pub const USER: Icon = Icon {
    name: "user",
    els: &[
        PathEl::MoveTo(Point::new(8.0, 7.0)),
        PathEl::CurveTo(Point::new(8.0, 9.209139), Point::new(9.790861, 11.0), Point::new(12.0, 11.0)),
        PathEl::CurveTo(Point::new(14.209139, 11.0), Point::new(16.0, 9.209139), Point::new(16.0, 7.0)),
        PathEl::CurveTo(Point::new(16.0, 4.790861), Point::new(14.209139, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(9.790861, 3.0), Point::new(8.0, 4.790861), Point::new(8.0, 7.0)),
        PathEl::MoveTo(Point::new(6.0, 21.0)),
        PathEl::LineTo(Point::new(6.0, 19.0)),
        PathEl::CurveTo(Point::new(6.0, 16.790861), Point::new(7.790861, 15.0), Point::new(10.0, 15.0)),
        PathEl::LineTo(Point::new(14.0, 15.0)),
        PathEl::CurveTo(Point::new(16.209139, 15.0), Point::new(18.0, 16.790861), Point::new(18.0, 19.0)),
        PathEl::LineTo(Point::new(18.0, 21.0)),
    ],
};

/// Tabler outline `world`.
#[rustfmt::skip]
pub const WORLD: Icon = Icon {
    name: "world",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(3.6, 9.0)),
        PathEl::LineTo(Point::new(20.4, 9.0)),
        PathEl::MoveTo(Point::new(3.6, 15.0)),
        PathEl::LineTo(Point::new(20.4, 15.0)),
        PathEl::MoveTo(Point::new(11.5, 3.0)),
        PathEl::CurveTo(Point::new(8.06294, 8.507776), Point::new(8.06294, 15.492224), Point::new(11.5, 21.0)),
        PathEl::MoveTo(Point::new(12.5, 3.0)),
        PathEl::CurveTo(Point::new(15.93706, 8.507776), Point::new(15.93706, 15.492224), Point::new(12.5, 21.0)),
    ],
};

/// Tabler outline `world-longitude`.
#[rustfmt::skip]
pub const WORLD_LONGITUDE: Icon = Icon {
    name: "world-longitude",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 12.0)),
        PathEl::CurveTo(Point::new(3.0, 16.970563), Point::new(7.029437, 21.0), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(16.970563, 21.0), Point::new(21.0, 16.970563), Point::new(21.0, 12.0)),
        PathEl::CurveTo(Point::new(21.0, 7.029437), Point::new(16.970563, 3.0), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(7.029437, 3.0), Point::new(3.0, 7.029437), Point::new(3.0, 12.0)),
        PathEl::MoveTo(Point::new(11.5, 3.0)),
        PathEl::CurveTo(Point::new(8.64825, 5.112302), Point::new(6.966333, 8.451155), Point::new(6.966333, 12.0)),
        PathEl::CurveTo(Point::new(6.966333, 15.548845), Point::new(8.64825, 18.887698), Point::new(11.5, 21.0)),
        PathEl::MoveTo(Point::new(12.5, 3.0)),
        PathEl::CurveTo(Point::new(15.35175, 5.112302), Point::new(17.033667, 8.451155), Point::new(17.033667, 12.0)),
        PathEl::CurveTo(Point::new(17.033667, 15.548845), Point::new(15.35175, 18.887698), Point::new(12.5, 21.0)),
        PathEl::MoveTo(Point::new(12.0, 3.0)),
        PathEl::LineTo(Point::new(12.0, 21.0)),
    ],
};

/// Tabler outline `world-www`.
#[rustfmt::skip]
pub const WORLD_WWW: Icon = Icon {
    name: "world-www",
    els: &[
        PathEl::MoveTo(Point::new(19.5, 7.0)),
        PathEl::CurveTo(Point::new(17.826775, 4.495735), Point::new(15.011809, 2.99442), Point::new(12.0, 3.0)),
        PathEl::CurveTo(Point::new(8.993455, 2.998162), Point::new(6.184965, 4.499225), Point::new(4.516, 7.0)),
        PathEl::MoveTo(Point::new(11.5, 3.0)),
        PathEl::CurveTo(Point::new(10.720629, 4.248604), Point::new(10.106822, 5.593196), Point::new(9.674, 7.0)),
        PathEl::MoveTo(Point::new(12.5, 3.0)),
        PathEl::CurveTo(Point::new(13.280067, 4.2485), Point::new(13.894548, 5.593097), Point::new(14.328, 7.0)),
        PathEl::MoveTo(Point::new(19.5, 17.0)),
        PathEl::CurveTo(Point::new(17.826775, 19.504265), Point::new(15.011809, 21.00558), Point::new(12.0, 21.0)),
        PathEl::CurveTo(Point::new(8.993455, 21.001838), Point::new(6.184965, 19.500775), Point::new(4.516, 17.0)),
        PathEl::MoveTo(Point::new(11.5, 21.0)),
        PathEl::CurveTo(Point::new(10.720629, 19.751396), Point::new(10.106822, 18.406804), Point::new(9.674, 17.0)),
        PathEl::MoveTo(Point::new(12.5, 21.0)),
        PathEl::CurveTo(Point::new(13.280067, 19.7515), Point::new(13.894548, 18.406903), Point::new(14.328, 17.0)),
        PathEl::MoveTo(Point::new(2.0, 10.0)),
        PathEl::LineTo(Point::new(3.0, 14.0)),
        PathEl::LineTo(Point::new(4.5, 10.0)),
        PathEl::LineTo(Point::new(6.0, 14.0)),
        PathEl::LineTo(Point::new(7.0, 10.0)),
        PathEl::MoveTo(Point::new(17.0, 10.0)),
        PathEl::LineTo(Point::new(18.0, 14.0)),
        PathEl::LineTo(Point::new(19.5, 10.0)),
        PathEl::LineTo(Point::new(21.0, 14.0)),
        PathEl::LineTo(Point::new(22.0, 10.0)),
        PathEl::MoveTo(Point::new(9.5, 10.0)),
        PathEl::LineTo(Point::new(10.5, 14.0)),
        PathEl::LineTo(Point::new(12.0, 10.0)),
        PathEl::LineTo(Point::new(13.5, 14.0)),
        PathEl::LineTo(Point::new(14.5, 10.0)),
    ],
};

/// Tabler outline `x`.
#[rustfmt::skip]
pub const X: Icon = Icon {
    name: "x",
    els: &[
        PathEl::MoveTo(Point::new(18.0, 6.0)),
        PathEl::LineTo(Point::new(6.0, 18.0)),
        PathEl::MoveTo(Point::new(6.0, 6.0)),
        PathEl::LineTo(Point::new(18.0, 18.0)),
    ],
};

/// Tabler outline `zoom-in`.
#[rustfmt::skip]
pub const ZOOM_IN: Icon = Icon {
    name: "zoom-in",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 10.0)),
        PathEl::CurveTo(Point::new(3.0, 13.865993), Point::new(6.134007, 17.0), Point::new(10.0, 17.0)),
        PathEl::CurveTo(Point::new(13.865993, 17.0), Point::new(17.0, 13.865993), Point::new(17.0, 10.0)),
        PathEl::CurveTo(Point::new(17.0, 6.134007), Point::new(13.865993, 3.0), Point::new(10.0, 3.0)),
        PathEl::CurveTo(Point::new(6.134007, 3.0), Point::new(3.0, 6.134007), Point::new(3.0, 10.0)),
        PathEl::MoveTo(Point::new(7.0, 10.0)),
        PathEl::LineTo(Point::new(13.0, 10.0)),
        PathEl::MoveTo(Point::new(10.0, 7.0)),
        PathEl::LineTo(Point::new(10.0, 13.0)),
        PathEl::MoveTo(Point::new(21.0, 21.0)),
        PathEl::LineTo(Point::new(15.0, 15.0)),
    ],
};

/// Tabler outline `zoom-out`.
#[rustfmt::skip]
pub const ZOOM_OUT: Icon = Icon {
    name: "zoom-out",
    els: &[
        PathEl::MoveTo(Point::new(3.0, 10.0)),
        PathEl::CurveTo(Point::new(3.0, 13.865993), Point::new(6.134007, 17.0), Point::new(10.0, 17.0)),
        PathEl::CurveTo(Point::new(13.865993, 17.0), Point::new(17.0, 13.865993), Point::new(17.0, 10.0)),
        PathEl::CurveTo(Point::new(17.0, 6.134007), Point::new(13.865993, 3.0), Point::new(10.0, 3.0)),
        PathEl::CurveTo(Point::new(6.134007, 3.0), Point::new(3.0, 6.134007), Point::new(3.0, 10.0)),
        PathEl::MoveTo(Point::new(7.0, 10.0)),
        PathEl::LineTo(Point::new(13.0, 10.0)),
        PathEl::MoveTo(Point::new(21.0, 21.0)),
        PathEl::LineTo(Point::new(15.0, 15.0)),
    ],
};

/// Every icon in this set, sorted by name (binary-searchable).
#[rustfmt::skip]
pub const ALL: &[Icon] = &[
    ABC,
    ADJUSTMENTS,
    ALERT_TRIANGLE,
    ARROW_BACK_UP,
    ARROWS_JOIN,
    ARROWS_SORT,
    AXIS_X,
    AXIS_Y,
    BARCODE,
    BOOKMARK,
    BRACES,
    BRACKETS,
    BUCKET_DROPLET,
    BUILDING_BANK,
    BUILDING_COMMUNITY,
    BUILDING_FACTORY,
    CALENDAR,
    CALENDAR_EVENT,
    CALENDAR_STATS,
    CASH,
    CHART_AREA,
    CHART_BAR,
    CHART_CANDLE,
    CHART_DOTS,
    CHART_FUNNEL,
    CHART_HISTOGRAM,
    CHART_LINE,
    CHART_PIE,
    CHART_RADAR,
    CHART_SANKEY,
    CHART_TREEMAP,
    CHECK,
    CHECKBOX,
    CHEVRON_DOWN,
    CHEVRON_LEFT,
    CHEVRON_RIGHT,
    CHEVRON_UP,
    CIRCLE_CHECK,
    CIRCLE_X,
    CLOCK,
    CLOCK_HOUR_4,
    CLOUD,
    CODE,
    CODE_DOTS,
    COIN,
    COPY,
    COPY_OFF,
    CREDIT_CARD,
    CURRENCY_BITCOIN,
    CURRENT_LOCATION,
    CURSOR_TEXT,
    DATABASE,
    DNA,
    DOTS_VERTICAL,
    DOWNLOAD,
    EXTERNAL_LINK,
    EYE,
    EYE_OFF,
    FILE,
    FILE_IMPORT,
    FILTER,
    FINGERPRINT,
    FLASK,
    FOLD,
    FOLDER,
    GIT_BRANCH,
    GRID_DOTS,
    GRIP_VERTICAL,
    HASH,
    HIERARCHY,
    HOME,
    HOURGLASS,
    ID,
    INFO_CIRCLE,
    JSON,
    KEY,
    LAYOUT_COLUMNS,
    LAYOUT_SIDEBAR,
    LETTER_CASE,
    LINK,
    LIST,
    LIST_DETAILS,
    LIST_NUMBERS,
    LOADER_2,
    LOCK,
    MAIL,
    MAILBOX,
    MAP,
    MAP_PIN,
    MATH_FUNCTION,
    MAXIMIZE,
    MEDICAL_CROSS,
    MINIMIZE,
    NUMBERS,
    PACKAGE,
    PALETTE,
    PERCENTAGE,
    PHONE,
    PLANE,
    PLAYER_PAUSE,
    PLAYER_PLAY,
    PLAYER_STOP,
    QUESTION_MARK,
    REFRESH,
    ROW_INSERT_BOTTOM,
    RULER,
    SCHEMA,
    SCHOOL,
    SEARCH,
    SETTINGS,
    SHIELD_LOCK,
    SHIP,
    SORT_ASCENDING,
    SORT_DESCENDING,
    STETHOSCOPE,
    SUM,
    TABLE,
    TAG,
    TOGGLE_LEFT,
    TRANSFORM,
    TRASH,
    UNLINK,
    UPLOAD,
    USER,
    WORLD,
    WORLD_LONGITUDE,
    WORLD_WWW,
    X,
    ZOOM_IN,
    ZOOM_OUT,
];
