//! The usage rings: the 5-hour limit round the week's, with the logo inside.
//! One at each end of the resting island, and both again in the AI tab.

use chrono::{Local, TimeZone, Timelike};

use super::usage::{Board, Service, Usage};
use crate::config::Rgba;
use crate::i18n::{tr, trf};
use crate::layout::RectF;
use crate::taskbar::clock;
use crate::ui::brand::{Brand, Brands};
use crate::ui::painter::{Painter, TextStyle};
use crate::widgets::panel::arc;

const CLAUDE: Rgba = Rgba(0xE0, 0x7A, 0x4F, 0xFF);
const CODEX: Rgba = Rgba(0xB4, 0x8C, 0xF2, 0xFF);
const FULL: Rgba = Rgba(0xFF, 0x6B, 0x62, 0xFF);
/// From here on a limit is nearly gone, and its ring says so.
const NEARLY: f32 = 0.9;
/// A reading over an hour old, and the ring under what is used.
const OLD_ALPHA: u8 = 0x66;
const TRACK_ALPHA: u8 = 0x38;
/// A ring's radius at 100% clock (DIP).
const RADIUS: f32 = 12.0;
/// The AI tab's strip below the tiles.
const STRIP_H: f32 = 48.0;
/// Between the strip's two halves, and between it and the tiles.
const GAP: f32 = 6.0;
/// A ring's radius in the strip (DIP).
const STRIP_RADIUS: f32 = 18.0;

fn colour(service: Service, used: f32, old: bool) -> Rgba {
    let c = match service {
        _ if used >= NEARLY => FULL,
        Service::Claude => CLAUDE,
        Service::Codex => CODEX,
    };
    if old { Rgba(c.0, c.1, c.2, OLD_ALPHA) } else { c }
}

/// `at` as the clock shows it, with the day when it isn't today's.
fn when(at: i64, now: i64) -> String {
    let local = |t: i64| Local.timestamp_opt(t, 0).single();
    let (Some(at), Some(now)) = (local(at), local(now)) else { return String::new() };
    let time = clock::time_of((at.hour() * 60 + at.minute()) as u16);
    if at.date_naive() == now.date_naive() { time } else { format!("{} {time}", at.format("%d/%m")) }
}

fn logo(p: &mut Painter, brands: &mut Brands, (cx, cy): (f32, f32), side: f32, service: Service) {
    let brand = match service {
        Service::Claude => Brand::Claude,
        Service::Codex => Brand::ChatGpt,
    };
    brands.draw(p, brand, RectF { x: cx - side / 2.0, y: cy - side / 2.0, w: side, h: side });
}

/// One program's two limits: a ring each, over a faint full circle.
fn draw(p: &mut Painter, brands: &mut Brands, (cx, cy): (f32, f32), radius: f32, service: Service, usage: &Usage, now: i64) {
    let width = radius * 0.19;
    let old = usage.stale(now);
    for (r, limit) in [(radius, usage.five_hours), (radius - width - radius * 0.13, usage.week)] {
        let Some(limit) = limit else { continue };
        let used = limit.used_at(now);
        let c = colour(service, used, old);
        p.stroke(&arc(cx, cy, r, 1.0), width, Rgba(c.0, c.1, c.2, TRACK_ALPHA));
        if used > 0.0 {
            p.stroke(&arc(cx, cy, r, used), width, c);
        }
    }
    logo(p, brands, (cx, cy), radius * 0.8, service);
}

/// Draws a ring at each end of `area` and gives back what is left between them
/// for the clock. `room` is what the island was widened by for them.
pub fn beside(p: &mut Painter, brands: &mut Brands, area: RectF, room: f32, scale: f32, board: &Board, now: i64) -> RectF {
    if room <= 0.0 {
        return area;
    }
    let side = room / 2.0;
    let radius = (RADIUS * scale).min((area.h - 4.0) / 2.0);
    let cy = area.y + area.h / 2.0;
    let inner = side - radius - 2.0 * scale;
    let centres = [area.x + inner, area.x + area.w - inner];
    for ((service, usage), cx) in Service::ALL.into_iter().zip(board).zip(centres) {
        if let Some(usage) = usage {
            draw(p, brands, (cx, cy), radius, service, usage, now);
        }
    }
    RectF { x: area.x + side, w: (area.w - room).max(0.0), ..area }
}

/// A program's half of the AI tab's strip: its rings, then the same in words.
fn half(p: &mut Painter, brands: &mut Brands, r: RectF, service: Service, usage: Option<&Usage>, now: i64) {
    let (text, soft) = (p.theme.text, p.theme.subtext);
    p.round_rect(r, 10.0, Rgba(text.0, text.1, text.2, 0x12));
    let centre = (r.x + STRIP_RADIUS + 8.0, r.y + r.h / 2.0);
    let x = centre.0 + STRIP_RADIUS + 10.0;
    // Two lines sit in the middle when there is no third.
    let down = if usage.is_some() { 0.0 } else { 6.0 };
    let line = |y: f32, h: f32| RectF { x, y: r.y + y + down, w: (r.x + r.w - x - 6.0).max(0.0), h };
    let name = match service {
        Service::Claude => "Claude",
        Service::Codex => "Codex",
    };
    p.text(name, line(2.0, 16.0), &TextStyle { size: 12.0, weight: 600, color: text, ..TextStyle::default() });
    let numbers = TextStyle { size: 11.5, color: text, ..TextStyle::default() };
    let Some(usage) = usage else {
        logo(p, brands, centre, STRIP_RADIUS, service);
        p.text(tr("Couldn't read usage"), line(18.0, 15.0), &TextStyle { color: soft, ..numbers });
        return;
    };
    draw(p, brands, centre, STRIP_RADIUS, service, usage, now);
    let limits: Vec<String> = [(tr("5 hours"), usage.five_hours), (tr("Week"), usage.week)]
        .into_iter()
        .filter_map(|(label, limit)| Some(format!("{label} {}%", (limit?.used_at(now) * 100.0).round() as i32)))
        .collect();
    p.text(&limits.join(" · "), line(18.0, 15.0), &numbers);
    let mut noted = trf("As of {}", &[&when(usage.at, now)]);
    if let Some(at) = usage.five_hours.and_then(|l| l.resets_at).filter(|&at| at > now) {
        noted = format!("{noted} · {}", trf("Resets {}", &[&when(at, now)]));
    }
    p.text(&noted, line(33.0, 13.0), &TextStyle { size: 10.5, color: soft, ..TextStyle::default() });
}

/// The AI tab's strip at the foot of `area`; gives back what is left above it.
pub fn strip(p: &mut Painter, brands: &mut Brands, area: RectF, board: &Board, now: i64) -> RectF {
    let top = area.y + area.h - STRIP_H;
    let w = (area.w - GAP) / 2.0;
    for (i, (service, usage)) in Service::ALL.into_iter().zip(board).enumerate() {
        let r = RectF { x: area.x + i as f32 * (w + GAP), y: top, w, h: STRIP_H };
        half(p, brands, r, service, usage.as_ref(), now);
    }
    RectF { h: (top - GAP - area.y).max(0.0), ..area }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::usage::{Limit, Usage};

    const NOW: i64 = 1_767_610_800;

    fn usage(five: f32, week: f32, at: i64, resets_at: Option<i64>) -> Option<Usage> {
        Some(Usage { five_hours: Some(Limit { used: five, resets_at }), week: Some(Limit { used: week, resets_at: None }), at })
    }

    #[test]
    fn a_ring_is_red_from_ninety_percent_and_faded_when_old() {
        assert_eq!(colour(Service::Claude, 0.89, false), CLAUDE);
        assert_eq!(colour(Service::Codex, 0.2, false), CODEX);
        assert_eq!(colour(Service::Codex, 0.9, false), FULL);
        assert_eq!(colour(Service::Codex, 0.5, true), Rgba(CODEX.0, CODEX.1, CODEX.2, OLD_ALPHA));
    }

    #[test]
    fn a_time_from_another_day_says_which() {
        assert!(!when(NOW, NOW).is_empty());
        assert!(!when(NOW, NOW).contains('/'));
        assert!(when(NOW - 3 * 86_400, NOW).contains('/'));
    }

    #[test]
    fn picture_usage_rings_leave_the_middle_to_the_clock() {
        let board = [usage(0.14, 0.93, NOW, None), usage(0.62, 0.3, NOW - 7200, Some(NOW + 3600))];
        // Each picture has a device of its own, so logos of its own.
        let mut brands = Brands::default();
        crate::ui::painter::shot::take("usage-rings", 208, 30, |p| {
            let area = RectF { x: 0.0, y: 0.0, w: 208.0, h: 30.0 };
            let clock = beside(p, &mut brands, area, 60.0, 1.0, &board, NOW);
            assert_eq!((clock.x, clock.w), (30.0, 148.0));
            // Off, or nowhere to put them: the whole island is the clock's.
            assert_eq!(beside(p, &mut brands, area, 0.0, 1.0, &board, NOW).w, 208.0);
        });
        let mut brands = Brands::default();
        crate::ui::painter::shot::take("usage-strip", 528, 202, |p| {
            let area = RectF { x: 0.0, y: 0.0, w: 528.0, h: 202.0 };
            let above = strip(p, &mut brands, area, &board, NOW);
            assert!(above.h < 202.0 - STRIP_H && above.h > 120.0);
        });
        let mut brands = Brands::default();
        crate::ui::painter::shot::take("usage-strip-empty", 528, 202, |p| {
            strip(p, &mut brands, RectF { x: 0.0, y: 0.0, w: 528.0, h: 202.0 }, &[None, None], NOW);
        });
    }
}
