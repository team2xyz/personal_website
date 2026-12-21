//! Interaction core for Ahmad Rizky's portfolio page.
//!
//! Compiled from Rust to WebAssembly (`portfolio.wasm`) and driven by a
//! thin classic-script glue layer in `index.html`. All interaction
//! decisions live here: which expertise row is open, how the accordion
//! eases, how far the reader has scrolled, and which nav item is active.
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
