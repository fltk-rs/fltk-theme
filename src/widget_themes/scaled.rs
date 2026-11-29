//! Helpers for drawing frames in device pixels when the GUI is scaled.
//!
//! FLTK scales every drawing call by the screen's scaling factor. That works
//! for text and widgets, but the themes here are drawn pixel by pixel, and at
//! fractional factors a "1 unit" line becomes 1 or 2 pixels depending on where
//! it lands. The helpers below temporarily remove the scaling factor (see
//! `fl_override_scale()`), so a frame can be drawn in device pixels with line
//! widths and radii it picks itself.
//!
//! Only filled rectangles are used for drawing, since they are the one
//! primitive which gives the same pixels on every backend.
//!
//! Note that FLTK doesn't support `push_clip()` while the scale is removed.

use fltk::{app, draw, enums::Color};

/// FLTK's own rounding of a scaled coordinate
/// (see `Fl_Scalable_Graphics_Driver::floor()`).
fn scale_coord(v: i32, s: f32) -> i32 {
    let r = (v.abs() as f32 * s + 0.001) as i32;
    if v >= 0 {
        r
    } else {
        -r
    }
}

/// A frame's area in device pixels. The GUI scaling factor is removed while
/// this is alive, and restored when it's dropped.
pub(crate) struct Unscaled {
    /// The GUI scaling factor which was removed
    pub s: f32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    active: bool,
}

impl Unscaled {
    /// Removes the GUI scaling factor and converts the area to device pixels.
    ///
    /// Returns `None` when there is nothing to remove (the factor is 1, or
    /// the current drawing surface doesn't support removing it), in which
    /// case the caller should draw in FLTK units as usual.
    pub fn begin(x: i32, y: i32, w: i32, h: i32) -> Option<Self> {
        let s = draw::override_scale();
        if s == 1.0 {
            return None;
        }
        // Some drivers report the factor without removing it when drawing
        // offscreen. A second call tells whether the first one took effect.
        if draw::override_scale() != 1.0 {
            return None;
        }
        let px = scale_coord(x, s);
        let py = scale_coord(y, s);
        Some(Self {
            s,
            x: px,
            y: py,
            w: scale_coord(x + w, s) - px,
            h: scale_coord(y + h, s) - py,
            active: app::draw_frame_active(),
        })
    }

    /// Width in device pixels of a line which is 1 unit wide at 100%.
    /// Always a whole number of pixels, so every line has the same weight.
    pub fn line(&self) -> i32 {
        ((self.s + 0.25) as i32).max(1)
    }

    /// Converts a length in FLTK units to device pixels
    pub fn len(&self, units: f32) -> f32 {
        units * self.s
    }

    fn set_color(&self, c: Color) {
        draw::set_draw_color(if self.active { c } else { c.inactive() });
    }

    /// Fills the area, shrunk by `inset` pixels on each side
    pub fn fill(&self, inset: i32, c: Color) {
        let (w, h) = (self.w - 2 * inset, self.h - 2 * inset);
        if w > 0 && h > 0 {
            self.set_color(c);
            draw::draw_rectf(self.x + inset, self.y + inset, w, h);
        }
    }

    /// Fills a rectangle given relative to the area
    pub fn rectf(&self, dx: i32, dy: i32, w: i32, h: i32, c: Color) {
        if w > 0 && h > 0 {
            self.set_color(c);
            draw::draw_rectf(self.x + dx, self.y + dy, w, h);
        }
    }

    /// Draws the top side of a `t` pixels wide border
    pub fn top(&self, inset: i32, t: i32, c: Color) {
        self.rectf(inset, inset, self.w - 2 * inset, t, c);
    }

    /// Draws the bottom side of a `t` pixels wide border
    pub fn bottom(&self, inset: i32, t: i32, c: Color) {
        self.rectf(inset, self.h - inset - t, self.w - 2 * inset, t, c);
    }

    /// Draws the left and right sides of a `t` pixels wide border
    pub fn sides(&self, inset: i32, t: i32, c: Color) {
        self.rectf(inset, inset, t, self.h - 2 * inset, c);
        self.rectf(self.w - inset - t, inset, t, self.h - 2 * inset, c);
    }

    /// Draws the top and left sides of a `t` pixels wide border
    pub fn top_left(&self, inset: i32, t: i32, c: Color) {
        self.top(inset, t, c);
        self.rectf(inset, inset, t, self.h - 2 * inset, c);
    }

    /// Draws the bottom and right sides of a `t` pixels wide border
    pub fn bottom_right(&self, inset: i32, t: i32, c: Color) {
        self.bottom(inset, t, c);
        self.rectf(self.w - inset - t, inset, t, self.h - 2 * inset, c);
    }

    /// Draws a `t` pixels wide rectangular border
    pub fn border(&self, inset: i32, t: i32, c: Color) {
        self.top_left(inset, t, c);
        self.bottom_right(inset, t, c);
    }

    /// Draws nested borders like `draw_frame2()` does: every 4 letters of
    /// `ramp` give the gray levels of the bottom, right, top and left sides
    /// of one border, from the outside in. Sides are colored in pairs.
    pub fn frame2(&self, ramp: &str) {
        let t = self.line();
        let gray = |ch: u8| Color::gray_ramp(ch as i32 - 'A' as i32);
        for (k, sides) in ramp.as_bytes().chunks_exact(4).enumerate() {
            self.top_left(k as i32 * t, t, gray(sides[2]));
            self.bottom_right(k as i32 * t, t, gray(sides[0]));
        }
    }

    /// Draws a rounded frame described by `spec`.
    ///
    /// With `fill` unset only the borders are drawn. With `sideways` set the
    /// frame is drawn rotated, so the gradient runs from left to right.
    pub fn rounded(&self, spec: &RoundedSpec, fill: bool, sideways: bool) {
        // work in a space where the gradient always runs along y
        let (x, y, w, h) = if sideways {
            (self.y, self.x, self.h, self.w)
        } else {
            (self.x, self.y, self.w, self.h)
        };
        let t = self.line();
        let r = self
            .len(spec.radius)
            .min(w as f32 / 2.0)
            .min(h as f32 / 2.0);
        let mid = y + h / 2;
        // the column where the diagonal from bottom left to top right crosses a row
        let diagonal = |row: i32| x + y + (w + h) / 2 - row;
        let color = |b: &Border, row: i32| match b.2 {
            Blend::Split | Blend::Diagonal => {
                if row < mid {
                    b.0
                } else {
                    b.1
                }
            }
            Blend::Smooth => blend((b.0, b.1), row - y, h - 1),
        };
        let background = solid(Color::Background);
        let painter = Painter {
            sideways,
            active: self.active,
        };
        let mut shape = Shape { x, y, w, h, r };
        let mut under = &background;
        for (depth, border) in spec.borders.iter().enumerate() {
            let next = shape.inset(t);
            let hole = if fill { None } else { Some(next) };
            let highlight = if depth == 1 { spec.highlight } else { None };
            let top = shape.y + t;
            if let Blend::Diagonal = border.2 {
                painter.paint(
                    shape,
                    hole,
                    |row| (i32::MIN, diagonal(row)),
                    |_| border.0,
                    |_| under.0,
                );
                painter.paint(
                    shape,
                    hole,
                    |row| (diagonal(row), i32::MAX),
                    |_| border.1,
                    |_| under.1,
                );
            } else {
                painter.paint(
                    shape,
                    hole,
                    |_| (i32::MIN, i32::MAX),
                    |row| match highlight {
                        Some(c) if row < top => c,
                        _ => color(border, row),
                    },
                    |row| color(under, row),
                );
            }
            under = border;
            shape = next;
        }
        if !fill {
            return;
        }
        if spec.open_bottom {
            shape.h += t;
        }
        let highlight = if spec.borders.len() == 1 {
            spec.highlight
        } else {
            None
        };
        let (y0, y1) = (shape.y, shape.y + shape.h - 1);
        painter.paint(
            shape,
            None,
            |_| (i32::MIN, i32::MAX),
            |row| match (highlight, spec.fill) {
                (Some(c), _) if row < y0 + t => c,
                (_, Fill::Gradient(c1, c2)) => blend((c1, c2), row - y0, y1 - y0),
                (_, Fill::Split { top, bottom, at }) => {
                    let split = if at > 0.0 {
                        y + self.len(at) as i32
                    } else {
                        mid
                    };
                    if row < split {
                        blend(top, row - y0, split - 1 - y0)
                    } else {
                        blend(bottom, row - split, y1 - split)
                    }
                }
            },
            |row| color(under, row),
        );
    }
}

impl Drop for Unscaled {
    fn drop(&mut self) {
        draw::restore_scale(self.s);
    }
}

pub(crate) const fn rgb(hex: u32) -> Color {
    Color::from_hex(hex)
}

pub(crate) const fn pair(first: u32, second: u32) -> (Color, Color) {
    (rgb(first), rgb(second))
}

/// How the two colors of a border are laid out
#[derive(Clone, Copy)]
pub(crate) enum Blend {
    /// The first color in the upper half of the frame, the second in the lower
    Split,
    /// A gradient from the top of the frame to the bottom
    Smooth,
    /// The first color on the top left of the frame, the second on the
    /// bottom right
    Diagonal,
}

/// A border which is 1 unit wide at 100%
#[derive(Clone, Copy)]
pub(crate) struct Border(pub Color, pub Color, pub Blend);

pub(crate) const fn solid(c: Color) -> Border {
    Border(c, c, Blend::Split)
}

pub(crate) const fn split(top: u32, bottom: u32) -> Border {
    Border(rgb(top), rgb(bottom), Blend::Split)
}

pub(crate) const fn smooth(top: u32, bottom: u32) -> Border {
    Border(rgb(top), rgb(bottom), Blend::Smooth)
}

pub(crate) const fn diagonal(top_left: Color, bottom_right: Color) -> Border {
    Border(top_left, bottom_right, Blend::Diagonal)
}

/// What's inside the borders of a rounded frame
#[derive(Clone, Copy)]
pub(crate) enum Fill {
    /// A gradient from top to bottom
    Gradient(Color, Color),
    /// Two gradients, meeting `at` units from the top of the frame, or in
    /// the middle of it when `at` is 0
    Split {
        top: (Color, Color),
        bottom: (Color, Color),
        at: f32,
    },
}

pub(crate) const fn flat(c: Color) -> Fill {
    Fill::Gradient(c, c)
}

pub(crate) const fn gradient_fill(top: u32, bottom: u32) -> Fill {
    Fill::Gradient(rgb(top), rgb(bottom))
}

/// Describes a rounded frame: nested borders and a fill
pub(crate) struct RoundedSpec<'a> {
    /// Corner radius of the outer border in FLTK units. A radius of 0 gives
    /// a rectangle, and a huge one a circle, as it's limited to half the
    /// size of the frame.
    pub radius: f32,
    /// Borders, from the outside in
    pub borders: &'a [Border],
    /// Color of the top side of whatever is directly inside the outer border
    pub highlight: Option<Color>,
    pub fill: Fill,
    /// The innermost border has no bottom side
    pub open_bottom: bool,
}

/// The color `i` steps out of `n` into the gradient
fn blend(gradient: (Color, Color), i: i32, n: i32) -> Color {
    let f = if n > 0 {
        (i as f32 / n as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Color::color_average(gradient.0, gradient.1, 1.0 - f)
}

/// A rounded rectangle in device pixels
#[derive(Clone, Copy)]
struct Shape {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    r: f32,
}

impl Shape {
    fn inset(self, d: i32) -> Self {
        Self {
            x: self.x + d,
            y: self.y + d,
            w: self.w - 2 * d,
            h: self.h - 2 * d,
            r: (self.r - d as f32).max(0.0),
        }
    }

    fn is_empty(self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    /// How much of the pixel in column `j` of row `i` (both counted from the
    /// nearest corner of the shape) is covered, from 0 to 1.
    fn coverage(self, i: i32, j: i32) -> f32 {
        let dx = self.r - j as f32 - 0.5;
        let dy = self.r - i as f32 - 0.5;
        if dx <= 0.0 || dy <= 0.0 {
            return 1.0;
        }
        (self.r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0)
    }

    /// Row counted from the nearest of the top and bottom sides
    fn corner_row(self, row: i32) -> i32 {
        (row - self.y).min(self.y + self.h - 1 - row)
    }

    /// The span `[x0, x1)` of pixels in `row` which are at least `min` covered
    fn span(self, row: i32, min: f32) -> (i32, i32) {
        if self.is_empty() || row < self.y || row >= self.y + self.h {
            return (0, 0);
        }
        let i = self.corner_row(row);
        let mut j = 0;
        while 2 * j < self.w && self.coverage(i, j) < min {
            j += 1;
        }
        (self.x + j, self.x + self.w - j)
    }
}

const FULL: f32 = 0.99;

/// Two spans `[from, to)` of pixels in a row and their color
type Row = (i32, i32, i32, i32, Color);

struct Painter {
    sideways: bool,
    active: bool,
}

impl Painter {
    fn rectf(&self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        draw::set_draw_color(if self.active { c } else { c.inactive() });
        if self.sideways {
            draw::draw_rectf(y, x, h, w);
        } else {
            draw::draw_rectf(x, y, w, h);
        }
    }

    /// Fills `shape` row by row, leaving out `hole`.
    ///
    /// `clip` limits the columns `[from, to)` filled in a row. `fg` gives
    /// the fill color of a row, and `under` the color the row has before
    /// filling, which the pixels on the rounded edge are mixed with.
    fn paint(
        &self,
        shape: Shape,
        hole: Option<Shape>,
        clip: impl Fn(i32) -> (i32, i32),
        fg: impl Fn(i32) -> Color,
        under: impl Fn(i32) -> Color,
    ) {
        if shape.is_empty() {
            return;
        }
        // rows which look the same are collected and filled in one go
        let mut run: Option<(Row, i32, i32)> = None;
        let flush = |run: Option<(Row, i32, i32)>| {
            if let Some(((a0, a1, b0, b1, c), y, n)) = run {
                self.rectf(a0, y, a1 - a0, n, c);
                self.rectf(b0, y, b1 - b0, n, c);
            }
        };
        for row in shape.y..shape.y + shape.h {
            let c = fg(row);
            let (from, to) = clip(row);
            let (x0, x1) = shape.span(row, FULL);
            let (hx0, hx1) = match hole {
                Some(hole) => {
                    let (a, b) = hole.span(row, 0.5);
                    (a.max(x0), b.min(x1))
                }
                None => (x1, x1),
            };
            // partly covered pixels on the rounded edge
            let i = shape.corner_row(row);
            for j in 0..x0 - shape.x {
                let cov = shape.coverage(i, j);
                if cov > 1.0 - FULL {
                    let mixed = Color::color_average(c, under(row), cov);
                    for x in [shape.x + j, shape.x + shape.w - 1 - j] {
                        if x >= from && x < to {
                            self.rectf(x, row, 1, 1, mixed);
                        }
                    }
                }
            }
            // what's left of the hole, and what's right of it
            let key = (x0.max(from), hx0.min(to), hx1.max(from), x1.min(to), c);
            run = match run {
                Some((k, y, n)) if k == key => Some((k, y, n + 1)),
                other => {
                    flush(other);
                    Some((key, row, 1))
                }
            };
        }
        flush(run);
    }
}

/// Draws a gradient over the lines from `from` to `to` (inclusive) along one
/// axis, each line spanning `a1` to `a2` (inclusive) on the other axis.
/// The gradient gets one step per device pixel whatever the GUI scale.
pub(crate) fn gradient(a1: i32, a2: i32, from: i32, to: i32, c1: Color, c2: Color, vertical: bool) {
    if a2 < a1 || to < from {
        return;
    }
    let (ux, uy, uw, uh) = if vertical {
        (a1, from, a2 - a1 + 1, to - from + 1)
    } else {
        (from, a1, to - from + 1, a2 - a1 + 1)
    };
    let active = app::draw_frame_active();
    let line = |x: i32, y: i32, w: i32, h: i32, i: i32, n: i32| {
        let c = blend((c1, c2), i, n - 1);
        draw::set_draw_color(if active { c } else { c.inactive() });
        if vertical {
            draw::draw_rectf(x, y + i, w, 1);
        } else {
            draw::draw_rectf(x + i, y, 1, h);
        }
    };
    let steps = |w: i32, h: i32| if vertical { h } else { w };
    match Unscaled::begin(ux, uy, uw, uh) {
        Some(d) => {
            let n = steps(d.w, d.h);
            for i in 0..n {
                line(d.x, d.y, d.w, d.h, i, n);
            }
        }
        None => {
            let n = steps(uw, uh);
            for i in 0..n {
                line(ux, uy, uw, uh, i, n);
            }
        }
    }
}
