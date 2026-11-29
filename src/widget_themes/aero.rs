use super::*;
use fltk::{app, enums::Color, misc::Tooltip};

// The frames below are drawn pixel by pixel, which is only right when the GUI
// isn't scaled. When it is, they are drawn in device pixels instead, from the
// descriptions which follow.

const BUTTON_RADIUS: f32 = 2.5;

const BUTTON_FILL: Fill = Fill::Split {
    top: pair(0xF1F1F1, 0xEAEAEA),
    bottom: pair(0xDCDCDC, 0xCECECE),
    at: 0.0,
};

const HOVERED_FILL: Fill = Fill::Split {
    top: pair(0xE9F5FC, 0xD8EFFB),
    bottom: pair(0xBDE5FC, 0xA7D8F4),
    at: 0.0,
};

const BUTTON_UP: RoundedSpec = RoundedSpec {
    radius: BUTTON_RADIUS,
    borders: &[solid(rgb(0x707070)), split(0xFBFBFB, 0xF2F2F2)],
    highlight: None,
    fill: BUTTON_FILL,
    open_bottom: false,
};

const HOVERED_UP: RoundedSpec = RoundedSpec {
    borders: &[solid(rgb(0x3C7FB0)), split(0xF9FCFD, 0xE7F4FB)],
    fill: HOVERED_FILL,
    ..BUTTON_UP
};

const DEPRESSED_DOWN: RoundedSpec = RoundedSpec {
    borders: &[solid(rgb(0x2C628B)), split(0x9DAFB9, 0x5592B5)],
    fill: Fill::Split {
        top: pair(0xE4F3FB, 0xC4E5F6),
        bottom: pair(0x98D1EF, 0x68B3DB),
        at: 0.0,
    },
    open_bottom: true,
    ..BUTTON_UP
};

const DEFAULT_BUTTON_UP: RoundedSpec = RoundedSpec {
    borders: &[
        solid(rgb(0x3C7FB1)),
        split(0x40D7FC, 0x35CEF4),
        split(0xD2EEF6, 0xB0D1DC),
    ],
    fill: Fill::Split {
        top: pair(0xF0F3F5, 0xE9EEF1),
        bottom: pair(0xD7E1E7, 0xC8D5DD),
        at: 0.0,
    },
    ..BUTTON_UP
};

const DEFAULT_HOVERED_UP: RoundedSpec = RoundedSpec {
    fill: HOVERED_FILL,
    ..DEFAULT_BUTTON_UP
};

const RADIO_ROUND_DOWN: RoundedSpec = RoundedSpec {
    radius: f32::MAX,
    borders: &[
        solid(rgb(0x8F8F8F)),
        solid(rgb(0xF4F4F4)),
        diagonal(rgb(0xAEAEAE), rgb(0xE4E4E4)),
    ],
    highlight: None,
    fill: flat(rgb(0xF5F5F5)),
    open_bottom: false,
};

fn scaled_input_frame(d: &Unscaled, t: i32) {
    use fltk::draw::draw_rectf;
    let (x, y, w, h) = (d.x, d.y, d.w, d.h);
    let set_color = |hex| set_draw_color(activated_color(rgb(hex)));
    // top border
    set_color(0xAAACB2);
    draw_rectf(x + t, y, w - 2 * t, t);
    // side borders
    set_color(0xDADEE5);
    draw_rectf(x, y + t, t, h - 2 * t);
    draw_rectf(x + w - t, y + t, t, h - 2 * t);
    // bottom border
    set_color(0xE2E8EE);
    draw_rectf(x + t, y + h - t, w - 2 * t, t);
    // inner corners
    set_color(0xE8EBEF);
    draw_rectf(x + t, y + t, t, t);
    draw_rectf(x + w - 2 * t, y + t, t, t);
    draw_rectf(x + t, y + h - 2 * t, t, t);
    draw_rectf(x + w - 2 * t, y + h - 2 * t, t, t);
}

pub(crate) fn aero_button_up_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&BUTTON_UP, false, w < h);
        return;
    }
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0x70, 0x70, 0x70)));
    draw_xyline(x + 2, y, x + w - 3);
    draw_xyline(x + 2, y + h - 1, x + w - 3);
    draw_yxline(x, y + 2, y + h - 3);
    draw_yxline(x + w - 1, y + 2, y + h - 3);
    // top inner borders
    set_draw_color(activated_color(Color::from_rgb(0xFB, 0xFB, 0xFB)));
    draw_xyline(x + 2, y + 1, x + w - 3);
    draw_yxline(x + 1, y + 2, y + h / 2 - 1);
    draw_yxline(x + w - 2, y + 2, y + h / 2 - 1);
    draw_point(x + 2, y + 2);
    draw_point(x + w - 3, y + 2);
    // bottom inner borders
    set_draw_color(activated_color(Color::from_rgb(0xF2, 0xF2, 0xF2)));
    draw_yxline(x + 1, y + h / 2, y + h - 3);
    draw_yxline(x + w - 2, y + h / 2, y + h - 3);
    draw_xyline(x + 2, y + h - 2, x + w - 3);
    draw_point(x + 2, y + h - 3);
    draw_point(x + w - 3, y + h - 3);
    // top corners
    set_draw_color(activated_color(Color::from_rgb(0x90, 0x90, 0x90)));
    draw_xyline2(x, y + 1, x + 1, y);
    draw_yxline2(x + w - 2, y, y + 1, x + w - 1);
    // bottom corners
    set_draw_color(activated_color(Color::from_rgb(0x88, 0x88, 0x88)));
    draw_xyline2(x, y + h - 2, x + 1, y + h - 1);
    draw_yxline2(x + w - 2, y + h - 1, y + h - 2, x + w - 1);
}

pub(crate) fn aero_button_up_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&BUTTON_UP, true, w < h);
        return;
    }
    if w >= h {
        // top gradient
        vertical_gradient(
            x + 2,
            y + 2,
            x + w - 3,
            y + h / 2 - 1,
            activated_color(Color::from_rgb(0xF1, 0xF1, 0xF1)),
            activated_color(Color::from_rgb(0xEA, 0xEA, 0xEA)),
        );
        // bottom gradient
        vertical_gradient(
            x + 2,
            y + h / 2,
            x + w - 3,
            y + h - 3,
            activated_color(Color::from_rgb(0xDC, 0xDC, 0xDC)),
            activated_color(Color::from_rgb(0xCE, 0xCE, 0xCE)),
        );
    } else {
        // left gradient
        horizontal_gradient(
            x + 2,
            y + 2,
            x + w / 2 - 1,
            y + h - 3,
            activated_color(Color::from_rgb(0xF1, 0xF1, 0xF1)),
            activated_color(Color::from_rgb(0xEA, 0xEA, 0xEA)),
        );
        // right gradient
        horizontal_gradient(
            x + w / 2,
            y + 2,
            x + w - 3,
            y + h - 3,
            activated_color(Color::from_rgb(0xDC, 0xDC, 0xDC)),
            activated_color(Color::from_rgb(0xCE, 0xCE, 0xCE)),
        );
    }
    aero_button_up_frame(x, y, w, h, c);
}

pub(crate) fn aero_check_down_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.border(0, t, rgb(0x8F8F8F));
        d.border(t, t, rgb(0xF4F4F4));
        d.bottom_right(2 * t, t, rgb(0xE9E9EA));
        d.top_left(2 * t, t, rgb(0xAEB3B9));
        return;
    }
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0x8F, 0x8F, 0x8F)));
    draw_rect(x, y, w, h);
    // middle border
    set_draw_color(activated_color(Color::from_rgb(0xF4, 0xF4, 0xF4)));
    draw_rect(x + 1, y + 1, w - 2, h - 2);
    // top and left inner borders
    set_draw_color(activated_color(Color::from_rgb(0xAE, 0xB3, 0xB9)));
    draw_yxline2(x + 2, y + h - 3, y + 2, x + w - 3);
    // bottom and right inner borders
    set_draw_color(activated_color(Color::from_rgb(0xE9, 0xE9, 0xEA)));
    draw_xyline2(x + 3, y + h - 3, x + w - 3, y + 3);
}

pub(crate) fn aero_check_down_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.fill(2 * t, rgb(0xF5F5F5));
        d.border(0, t, rgb(0x8F8F8F));
        d.border(t, t, rgb(0xF4F4F4));
        d.bottom_right(2 * t, t, rgb(0xE9E9EA));
        d.top_left(2 * t, t, rgb(0xAEB3B9));
        return;
    }
    set_draw_color(activated_color(Color::from_rgb(0xF5, 0xF5, 0xF5)));
    draw_rectf(x + 3, y + 3, w - 6, h - 6);
    aero_check_down_frame(x, y, w, h, c);
}

pub(crate) fn aero_panel_thin_up_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.top_left(0, t, rgb(0xFAFAFA));
        d.bottom_right(0, t, rgb(0xC9C9C9));
        return;
    }
    // top and left borders
    set_draw_color(activated_color(Color::from_rgb(0xFA, 0xFA, 0xFA)));
    draw_yxline2(x, y + h - 2, y, x + w - 2);
    // bottom and right borders
    set_draw_color(activated_color(Color::from_rgb(0xC9, 0xC9, 0xC9)));
    draw_xyline2(x, y + h - 1, x + w - 1, y);
}

pub(crate) fn aero_panel_thin_up_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.fill(0, c);
        d.top_left(0, t, rgb(0xFAFAFA));
        d.bottom_right(0, t, rgb(0xC9C9C9));
        return;
    }
    set_draw_color(activated_color(c));
    draw_rectf(x + 1, y + 1, w - 2, h - 2);
    aero_panel_thin_up_frame(x, y, w, h, c);
}

pub(crate) fn aero_spacer_thin_down_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.top_left(0, t, rgb(0xC9C9C9));
        d.bottom_right(0, t, rgb(0xFAFAFA));
        return;
    }
    // top and left borders
    set_draw_color(activated_color(Color::from_rgb(0xC9, 0xC9, 0xC9)));
    draw_yxline2(x, y + h - 2, y, x + w - 2);
    // bottom and right borders
    set_draw_color(activated_color(Color::from_rgb(0xFA, 0xFA, 0xFA)));
    draw_xyline2(x, y + h - 1, x + w - 1, y);
}

pub(crate) fn aero_spacer_thin_down_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.fill(0, c);
        d.top_left(0, t, rgb(0xC9C9C9));
        d.bottom_right(0, t, rgb(0xFAFAFA));
        return;
    }
    set_draw_color(activated_color(c));
    draw_rectf(x + 1, y + 1, w - 2, h - 2);
    aero_spacer_thin_down_frame(x, y, w, h, c);
}

pub(crate) fn aero_radio_round_down_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&RADIO_ROUND_DOWN, false, false);
        return;
    }
    // middle border
    set_draw_color(activated_color(Color::from_rgb(0xF4, 0xF4, 0xF4)));
    draw_arc(x + 1, y + 1, w - 2, h - 2, 0.0, 360.0);
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0x8F, 0x8F, 0x8F)));
    draw_arc(x, y, w, h, 0.0, 360.0);
    // top and left inner border
    set_draw_color(activated_color(Color::from_rgb(0xAE, 0xAE, 0xAE)));
    draw_arc(x + 2, y + 2, w - 4, h - 4, 45.0, 225.0);
    // bottom and right inner border
    set_draw_color(activated_color(Color::from_rgb(0xE4, 0xE4, 0xE4)));
    draw_arc(x + 2, y + 2, w - 4, h - 4, -135.0, 45.0);
}

pub(crate) fn aero_radio_round_down_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&RADIO_ROUND_DOWN, true, false);
        return;
    }
    set_draw_color(activated_color(Color::from_rgb(0xF5, 0xF5, 0xF5)));
    draw_pie(x + 2, y + 2, w - 4, h - 4, 0.0, 360.0);
    aero_radio_round_down_frame(x, y, w, h, c);
}

pub(crate) fn aero_hovered_up_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&HOVERED_UP, false, false);
        return;
    }
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0x3C, 0x7F, 0xB0)));
    draw_xyline(x + 2, y, x + w - 3);
    draw_xyline(x + 2, y + h - 1, x + w - 3);
    draw_yxline(x, y + 2, y + h - 3);
    draw_yxline(x + w - 1, y + 2, y + h - 3);
    // top inner borders
    set_draw_color(activated_color(Color::from_rgb(0xF9, 0xFC, 0xFD)));
    draw_xyline(x + 2, y + 1, x + w - 3);
    draw_yxline(x + 1, y + 2, y + h / 2 - 1);
    draw_yxline(x + w - 2, y + 2, y + h / 2 - 1);
    draw_point(x + 2, y + 2);
    draw_point(x + w - 3, y + 2);
    // bottom inner borders
    set_draw_color(activated_color(Color::from_rgb(0xE7, 0xF4, 0xFB)));
    draw_yxline(x + 1, y + h / 2, y + h - 3);
    draw_yxline(x + w - 2, y + h / 2, y + h - 3);
    draw_xyline(x + 2, y + h - 2, x + w - 3);
    draw_point(x + 2, y + h - 3);
    draw_point(x + w - 3, y + h - 3);
    // top corners
    set_draw_color(activated_color(Color::from_rgb(0x69, 0x9C, 0xC2)));
    draw_xyline2(x, y + 1, x + 1, y);
    draw_yxline2(x + w - 2, y, y + 1, x + w - 1);
    // bottom corners
    set_draw_color(activated_color(Color::from_rgb(0x64, 0x9A, 0xC2)));
    draw_xyline2(x, y + h - 2, x + 1, y + h - 1);
    draw_yxline2(x + w - 2, y + h - 1, y + h - 2, x + w - 1);
}

pub(crate) fn aero_hovered_up_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&HOVERED_UP, true, false);
        return;
    }
    // top gradient
    vertical_gradient(
        x + 2,
        y + 2,
        x + w - 3,
        y + h / 2 - 1,
        activated_color(Color::from_rgb(0xE9, 0xF5, 0xFC)),
        activated_color(Color::from_rgb(0xD8, 0xEF, 0xFB)),
    );
    // bottom gradient
    vertical_gradient(
        x + 2,
        y + h / 2,
        x + w - 3,
        y + h - 3,
        activated_color(Color::from_rgb(0xBD, 0xE5, 0xFC)),
        activated_color(Color::from_rgb(0xA7, 0xD8, 0xF4)),
    );
    aero_hovered_up_frame(x, y, w, h, c);
}

pub(crate) fn aero_depressed_down_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&DEPRESSED_DOWN, false, false);
        return;
    }
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0x2C, 0x62, 0x8B)));
    draw_xyline(x + 2, y, x + w - 3);
    draw_xyline(x + 2, y + h - 1, x + w - 3);
    draw_yxline(x, y + 2, y + h - 3);
    draw_yxline(x + w - 1, y + 2, y + h - 3);
    // top inner borders
    set_draw_color(activated_color(Color::from_rgb(0x9D, 0xAF, 0xB9)));
    draw_xyline(x + 2, y + 1, x + w - 3);
    draw_yxline(x + 1, y + 2, y + h / 2 - 1);
    draw_yxline(x + w - 2, y + 2, y + h / 2 - 1);
    draw_point(x + 2, y + 2);
    draw_point(x + w - 3, y + 2);
    // bottom inner borders
    set_draw_color(activated_color(Color::from_rgb(0x55, 0x92, 0xB5)));
    draw_yxline(x + 1, y + h / 2, y + h - 3);
    draw_yxline(x + w - 2, y + h / 2, y + h - 3);
    // corners
    set_draw_color(activated_color(Color::from_rgb(0x33, 0x56, 0x71)));
    draw_xyline2(x, y + 1, x + 1, y);
    draw_xyline2(x, y + h - 2, x + 1, y + h - 1);
    draw_yxline2(x + w - 2, y, y + 1, x + w - 1);
    draw_yxline2(x + w - 2, y + h - 1, y + h - 2, x + w - 1);
}

pub(crate) fn aero_depressed_down_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&DEPRESSED_DOWN, true, false);
        return;
    }
    // top gradient
    vertical_gradient(
        x + 2,
        y + 2,
        x + w - 3,
        y + h / 2 - 1,
        activated_color(Color::from_rgb(0xE4, 0xF3, 0xFB)),
        activated_color(Color::from_rgb(0xC4, 0xE5, 0xF6)),
    );
    // bottom gradient
    vertical_gradient(
        x + 2,
        y + h / 2,
        x + w - 3,
        y + h - 2,
        activated_color(Color::from_rgb(0x98, 0xD1, 0xEF)),
        activated_color(Color::from_rgb(0x68, 0xB3, 0xDB)),
    );
    aero_depressed_down_frame(x, y, w, h, c);
}

pub(crate) fn aero_input_thin_down_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        scaled_input_frame(&d, t);
        return;
    }
    // top border
    set_draw_color(activated_color(Color::from_rgb(0xAA, 0xAC, 0xB2)));
    draw_xyline(x + 1, y, x + w - 2);
    // side borders
    set_draw_color(activated_color(Color::from_rgb(0xDA, 0xDE, 0xE5)));
    draw_yxline(x, y + 1, y + h - 2);
    draw_yxline(x + w - 1, y + 1, y + h - 2);
    // bottom border
    set_draw_color(activated_color(Color::from_rgb(0xE2, 0xE8, 0xEE)));
    draw_xyline(x + 1, y + h - 1, x + w - 2);
    // inner corners
    set_draw_color(activated_color(Color::from_rgb(0xE8, 0xEB, 0xEF)));
    draw_point(x + 1, y + 1);
    draw_point(x + w - 2, y + 1);
    draw_point(x + 1, y + h - 2);
    draw_point(x + w - 2, y + h - 2);
}

pub(crate) fn aero_input_thin_down_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.fill(t, c);
        scaled_input_frame(&d, t);
        return;
    }
    set_draw_color(activated_color(c));
    draw_rectf(x + 1, y + 1, w - 2, h - 2);
    aero_input_thin_down_frame(x, y, w, h, c);
}

pub(crate) fn aero_default_button_up_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&DEFAULT_BUTTON_UP, false, false);
        return;
    }
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0x3C, 0x7F, 0xB1)));
    draw_xyline(x + 2, y, x + w - 3);
    draw_xyline(x + 2, y + h - 1, x + w - 3);
    draw_yxline(x, y + 2, y + h - 3);
    draw_yxline(x + w - 1, y + 2, y + h - 3);
    // top inner borders
    set_draw_color(activated_color(Color::from_rgb(0x40, 0xD7, 0xFC)));
    draw_xyline(x + 2, y + 1, x + w - 3);
    draw_yxline(x + 1, y + 2, y + h / 2 - 1);
    draw_yxline(x + w - 2, y + 2, y + h / 2 - 1);
    draw_point(x + 2, y + 2);
    draw_point(x + w - 3, y + 2);
    // bottom inner borders
    set_draw_color(activated_color(Color::from_rgb(0x35, 0xCE, 0xF4)));
    draw_yxline(x + 1, y + h / 2, y + h - 3);
    draw_yxline(x + w - 2, y + h / 2, y + h - 3);
    draw_xyline(x + 2, y + h - 2, x + w - 3);
    draw_point(x + 2, y + h - 3);
    draw_point(x + w - 3, y + h - 3);
    // top innermost borders
    set_draw_color(activated_color(Color::from_rgb(0xD2, 0xEE, 0xF6)));
    draw_xyline(x + 3, y + 2, x + w - 4);
    draw_yxline(x + 2, y + 3, y + h / 2 - 1);
    draw_yxline(x + w - 3, y + 3, y + h / 2 - 1);
    // bottom innermost borders
    set_draw_color(activated_color(Color::from_rgb(0xB0, 0xD1, 0xDC)));
    draw_yxline(x + 2, y + h / 2, y + h - 4);
    draw_yxline(x + w - 3, y + h / 2, y + h - 4);
    draw_xyline(x + 3, y + h - 3, x + w - 4);
    // top corners
    set_draw_color(activated_color(Color::from_rgb(0x3A, 0x93, 0xC2)));
    draw_xyline2(x, y + 1, x + 1, y);
    draw_yxline2(x + w - 2, y, y + 1, x + w - 1);
    // bottom corners
    set_draw_color(activated_color(Color::from_rgb(0x38, 0x91, 0xC1)));
    draw_xyline2(x, y + h - 2, x + 1, y + h - 1);
    draw_yxline2(x + w - 2, y + h - 1, y + h - 2, x + w - 1);
}

pub(crate) fn aero_default_button_up_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&DEFAULT_BUTTON_UP, true, false);
        return;
    }
    // top gradient
    vertical_gradient(
        x + 3,
        y + 3,
        x + w - 4,
        y + h / 2 - 1,
        activated_color(Color::from_rgb(0xF0, 0xF3, 0xF5)),
        activated_color(Color::from_rgb(0xE9, 0xEE, 0xF1)),
    );
    // bottom gradient
    vertical_gradient(
        x + 3,
        y + h / 2,
        x + w - 4,
        y + h - 4,
        activated_color(Color::from_rgb(0xD7, 0xE1, 0xE7)),
        activated_color(Color::from_rgb(0xC8, 0xD5, 0xDD)),
    );
    aero_default_button_up_frame(x, y, w, h, c);
}

pub(crate) fn aero_default_hovered_up_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        d.rounded(&DEFAULT_HOVERED_UP, true, false);
        return;
    }
    // top gradient
    vertical_gradient(
        x + 2,
        y + 2,
        x + w - 3,
        y + h / 2 - 1,
        activated_color(Color::from_rgb(0xE9, 0xF5, 0xFC)),
        activated_color(Color::from_rgb(0xD8, 0xEF, 0xFB)),
    );
    // bottom gradient
    vertical_gradient(
        x + 2,
        y + h / 2,
        x + w - 3,
        y + h - 3,
        activated_color(Color::from_rgb(0xBD, 0xE5, 0xFC)),
        activated_color(Color::from_rgb(0xA7, 0xD8, 0xF4)),
    );
    aero_default_button_up_frame(x, y, w, h, c);
}

pub(crate) fn aero_tabs_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.border(0, t, rgb(0x888B94));
        return;
    }
    set_draw_color(activated_color(Color::from_rgb(0x88, 0x8B, 0x94)));
    draw_rect(x, y, w, h);
}

pub(crate) fn aero_tabs_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.fill(t, c);
        d.border(0, t, rgb(0x888B94));
        return;
    }
    set_draw_color(activated_color(c));
    draw_rectf(x + 1, y + 1, w - 2, h - 2);
    aero_tabs_frame(x, y, w, h, c);
}

pub(crate) fn aero_swatch_frame(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.border(0, t, rgb(0xA0A0A0));
        d.border(t, t, rgb(0xFFFFFF));
        return;
    }
    // outer border
    set_draw_color(activated_color(Color::from_rgb(0xA0, 0xA0, 0xA0)));
    draw_rect(x, y, w, h);
    // inner border
    set_draw_color(activated_color(Color::from_rgb(0xFF, 0xFF, 0xFF)));
    draw_rect(x + 1, y + 1, w - 2, h - 2);
}

pub(crate) fn aero_swatch_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    if let Some(d) = Unscaled::begin(x, y, w, h) {
        let t = d.line();
        d.fill(2 * t, c);
        d.border(0, t, rgb(0xA0A0A0));
        d.border(t, t, rgb(0xFFFFFF));
        return;
    }
    set_draw_color(activated_color(c));
    draw_rectf(x + 2, y + 2, w - 4, h - 4);
    aero_swatch_frame(x, y, w, h, c);
}

pub(crate) fn use_aero_scheme() {
    app::set_scheme(app::Scheme::Gtk);
    app::set_frame_type_cb(OS_BUTTON_UP_BOX, aero_button_up_box, 2, 2, 4, 4);
    app::set_frame_type_cb(OS_CHECK_DOWN_BOX, aero_check_down_box, 2, 2, 4, 4);
    app::set_frame_type_cb(OS_BUTTON_UP_FRAME, aero_button_up_frame, 2, 2, 4, 4);
    app::set_frame_type_cb(OS_CHECK_DOWN_FRAME, aero_check_down_frame, 2, 2, 4, 4);
    app::set_frame_type_cb(OS_PANEL_THIN_UP_BOX, aero_panel_thin_up_box, 1, 1, 2, 2);
    app::set_frame_type_cb(
        OS_SPACER_THIN_DOWN_BOX,
        aero_spacer_thin_down_box,
        1,
        1,
        2,
        2,
    );
    app::set_frame_type_cb(OS_PANEL_THIN_UP_FRAME, aero_panel_thin_up_frame, 1, 1, 2, 2);
    app::set_frame_type_cb(
        OS_SPACER_THIN_DOWN_FRAME,
        aero_spacer_thin_down_frame,
        1,
        1,
        2,
        2,
    );
    app::set_frame_type_cb(
        OS_RADIO_ROUND_DOWN_BOX,
        aero_radio_round_down_box,
        3,
        3,
        6,
        6,
    );
    app::set_frame_type_cb(OS_HOVERED_UP_BOX, aero_hovered_up_box, 2, 2, 4, 4);
    app::set_frame_type_cb(OS_DEPRESSED_DOWN_BOX, aero_depressed_down_box, 2, 2, 4, 4);
    app::set_frame_type_cb(OS_HOVERED_UP_FRAME, aero_hovered_up_frame, 2, 2, 4, 4);
    app::set_frame_type_cb(
        OS_DEPRESSED_DOWN_FRAME,
        aero_depressed_down_frame,
        2,
        2,
        4,
        4,
    );
    app::set_frame_type_cb(OS_INPUT_THIN_DOWN_BOX, aero_input_thin_down_box, 1, 2, 2, 4);
    app::set_frame_type_cb(
        OS_INPUT_THIN_DOWN_FRAME,
        aero_input_thin_down_frame,
        1,
        2,
        2,
        4,
    );
    app::set_frame_type_cb(
        OS_DEFAULT_BUTTON_UP_BOX,
        aero_default_button_up_box,
        2,
        2,
        4,
        4,
    );
    app::set_frame_type_cb(
        OS_DEFAULT_HOVERED_UP_BOX,
        aero_default_hovered_up_box,
        2,
        2,
        4,
        4,
    );
    app::set_frame_type2(OS_DEFAULT_DEPRESSED_DOWN_BOX, OS_DEPRESSED_DOWN_BOX);
    app::set_frame_type2(OS_TOOLBAR_BUTTON_HOVER_BOX, FrameType::FlatBox);
    app::set_frame_type_cb(OS_TABS_BOX, aero_tabs_box, 2, 1, 4, 2);
    app::set_frame_type_cb(OS_SWATCH_BOX, aero_swatch_box, 2, 2, 4, 4);
    app::set_frame_type2(OS_MINI_BUTTON_UP_BOX, OS_BUTTON_UP_BOX);
    app::set_frame_type2(OS_MINI_DEPRESSED_DOWN_BOX, OS_DEPRESSED_DOWN_BOX);
    app::set_frame_type2(OS_MINI_BUTTON_UP_FRAME, OS_BUTTON_UP_FRAME);
    app::set_frame_type2(OS_MINI_DEPRESSED_DOWN_FRAME, OS_DEPRESSED_DOWN_FRAME);
    app::set_frame_type2(FrameType::UpBox, OS_BUTTON_UP_BOX);
    app::set_frame_type2(FrameType::DownBox, OS_CHECK_DOWN_BOX);
    app::set_frame_type2(FrameType::RoundDownBox, OS_RADIO_ROUND_DOWN_BOX);
    app::set_frame_type2(OS_BG_BOX, FrameType::FlatBox);
    app::set_frame_type2(OS_BG_DOWN_BOX, OS_BG_BOX);
    app::set_frame_type2(OS_TOOLBAR_FRAME, OS_PANEL_THIN_UP_FRAME);
}

pub(crate) fn use_aero_colors() {
    app::background(0xF0, 0xF0, 0xF0);
    app::background2(0xFF, 0xFF, 0xFF);
    app::foreground(0x00, 0x00, 0x00);
    app::set_color(Color::Inactive, 0x6F, 0x6F, 0x6F);
    app::set_color(Color::Selection, 0x33, 0x99, 0xFF);
    app::set_color(Color::Free, 0xFF, 0xFF, 0xFF);
    Tooltip::set_color(Color::from_rgb(0xFF, 0xFF, 0xF0));
    Tooltip::set_text_color(Color::Foreground);
}

pub(crate) fn use_aero_theme() {
    use_aero_scheme();
    use_aero_colors();
    use_native_settings();
}
