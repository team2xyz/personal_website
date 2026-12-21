//! Interaction core for Ahmad Rizky's portfolio page.
//!
//! Compiled from Rust to WebAssembly (`portfolio.wasm`) and driven by a
//! thin classic-script glue layer in `index.html`. All interaction
//! decisions live here: which expertise row is open, how the accordion
//! eases, how far the reader has scrolled, which nav item is active, and
//! every motion curve on the page — the hero letter reveal, the staggered
//! scroll reveals, the marquee drift, and the hero parallax. The glue
//! layer only applies the numbers this core returns to transform/opacity.
//!
//! Build:
//!   rustc --edition 2021 --target wasm32-unknown-unknown \
//!         --crate-type cdylib -O -C panic=abort -C lto=fat \
//!         -C codegen-units=1 -C strip=symbols \
//!         -o portfolio.wasm portfolio.rs

/// Index of the currently open expertise row; `-1` means all closed.
/// The first row starts open, matching the markup.
static mut OPEN_ROW: i32 = 0;

/// Toggle row `index` and return the row that should now be open
/// (`-1` when the tap closed the open row). Only one row is ever open.
#[no_mangle]
pub extern "C" fn acc_toggle(index: i32) -> i32 {
    unsafe {
        OPEN_ROW = if OPEN_ROW == index { -1 } else { index };
        OPEN_ROW
    }
}

/// The row that is currently open (`-1` when all are closed).
#[no_mangle]
pub extern "C" fn acc_open() -> i32 {
    unsafe { OPEN_ROW }
}

/// Ease-in-out cubic for the accordion height animation.
/// Input is clamped to `0.0..=1.0`.
#[no_mangle]
pub extern "C" fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Reading progress as `0.0..=1.0` for the hairline at the top.
#[no_mangle]
pub extern "C" fn scroll_progress(scroll_y: f64, doc_height: f64, win_height: f64) -> f64 {
    let max = doc_height - win_height;
    if max <= 0.0 {
        0.0
    } else {
        (scroll_y / max).clamp(0.0, 1.0)
    }
}

/// Scrollspy: given the scroll position and the top offsets of the five
/// sections (About, Expertise, Tooling, Credentials, Contact), return the
/// index of the section the reader is in, or `-1` while still in the hero.
/// A section counts as reached slightly before its top hits the viewport.
#[no_mangle]
pub extern "C" fn spy(scroll_y: f64, a: f64, b: f64, c: f64, d: f64, e: f64) -> i32 {
    let tops = [a, b, c, d, e];
    let mut active = -1;
    for (i, top) in tops.iter().enumerate() {
        if scroll_y + 140.0 >= *top {
            active = i as i32;
        }
    }
    active
}

/// Exponential ease-out: fast arrival, long soft landing. This is the
/// house curve for reveals — decisive at first, then it settles.
#[no_mangle]
pub extern "C" fn ease_out_expo(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        1.0
    } else {
        1.0 - (-10.0 * t).exp2()
    }
}

/// A lightly damped spring for the hero letters: it overshoots by a
/// breath (about 2%) and settles exactly on 1.0, so type lands with
/// weight instead of gliding to a stop.
#[no_mangle]
pub extern "C" fn spring_soft(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        return 1.0;
    }
    // Damped oscillation around 1: e^(-7t) * cos(2.6t), mirrored.
    1.0 - (-7.0 * t).exp() * (2.6 * t).cos()
}

/// Stagger delay in milliseconds for the `index`-th element of a group:
/// `base + index * step`, capped so long lists never feel like waiting.
#[no_mangle]
pub extern "C" fn stagger_delay(index: i32, base_ms: f64, step_ms: f64, cap_ms: f64) -> f64 {
    let i = index.max(0) as f64;
    (base_ms + i * step_ms).min(cap_ms)
}

/// Reveal progress `0.0..=1.0` for an element that started `elapsed_ms`
/// ago, waits `delay_ms` (its stagger slot), then animates for
/// `duration_ms` on the house expo curve.
#[no_mangle]
pub extern "C" fn reveal_progress(elapsed_ms: f64, delay_ms: f64, duration_ms: f64) -> f64 {
    if duration_ms <= 0.0 {
        return 1.0;
    }
    ease_out_expo((elapsed_ms - delay_ms) / duration_ms)
}

/// Marquee offset in pixels (always `<= 0`): the track drifts left at
/// `px_per_ms` and wraps seamlessly every `loop_width` pixels, which is
/// the width of one copy of the keyword strip.
#[no_mangle]
pub extern "C" fn marquee_offset(elapsed_ms: f64, px_per_ms: f64, loop_width: f64) -> f64 {
    if loop_width <= 0.0 {
        return 0.0;
    }
    -((elapsed_ms * px_per_ms) % loop_width)
}

/// Hero parallax: the name block drifts down at `factor` of the scroll
/// speed while the hero leaves, capped at `max_px` so it never collides
/// with the section below.
#[no_mangle]
pub extern "C" fn parallax_offset(scroll_y: f64, factor: f64, max_px: f64) -> f64 {
    (scroll_y.max(0.0) * factor).min(max_px)
}
