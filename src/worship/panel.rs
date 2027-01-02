//! Native Worship dashboard, countdown and recent prayer alerts.

use std::time::Instant;
use chrono::Utc;
use windows::Foundation::Numerics::Vector2;
use windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY;

use super::{WorshipCfg, calc, picker::{Picker, PickerAction, Outcome}};
use crate::config::Rgba;
use crate::events::AppEvent;
use crate::i18n::{tr, trf};
use crate::layout::RectF;
use crate::panels::{Ctx, Panel, PanelId};
use crate::popups::PopupKind;
use crate::settings::edit::{save_key, toml_string};
use crate::ui::hit::{Action, HitRegion};
use crate::ui::painter::{Align, Painter, TextStyle};

const JADE: Rgba = Rgba(0x85, 0xCB, 0xBE, 0xFF);
const GLYPH: char = '\u{E708}';
const REVEAL_SECONDS: f32 = 0.65;

#[derive(Clone, Debug, PartialEq)]
pub enum WorshipAction { OpenCity, CityPicker(PickerAction), ToggleNotifications }

#[derive(Default)]
pub struct WorshipPanel {
    cfg: WorshipCfg,
    reveal: Option<Instant>,
    sent: Vec<(i64, bool)>,
    popups: Vec<PopupKind>,
    picker: Option<Picker>,
}

fn style(size: f32, weight: u16, color: Rgba, align: Align) -> TextStyle {
    TextStyle { size, weight, color, align, ellipsis: true, ..TextStyle::default() }
}

fn arc(cx: f32, cy: f32, r: f32, f: f32) -> Vec<Vector2> {
    let f = f.clamp(0.0, 1.0);
    let n = (f * 96.0).ceil().max(1.0) as usize;
    (0..=n).map(|i| {
        let (s, c) = (std::f32::consts::TAU * f * i as f32 / n as f32).sin_cos();
        Vector2 { x: cx + r * s, y: cy - r * c }
    }).collect()
}

fn alpha(c: Rgba, a: u8) -> Rgba { Rgba(c.0, c.1, c.2, a) }

impl WorshipPanel {
    fn follow(&mut self, ctx: &Ctx) {
        self.cfg = ctx.cfg.worship.clone();
    }

    fn close_picker(&mut self) {
        if let Some(mut picker) = self.picker.take() { picker.field.release(); }
    }

    fn picker_outcome(&mut self, outcome: Outcome) -> bool {
        match outcome {
            Outcome::Nothing => false,
            Outcome::Changed => true,
            Outcome::Close => { self.close_picker(); true }
            Outcome::Choose(city) => {
                match save_key("worship", "city", &toml_string(city.key())) {
                    Ok(_) => { self.cfg.city = city; self.close_picker(); self.animate(); }
                    Err(e) => self.popups.push(PopupKind::Error(e.to_string())),
                }
                true
            }
        }
    }

    fn animate(&mut self) {
        self.reveal = crate::ui::hover::animations_on().then(Instant::now);
    }

    fn progress(&self) -> f32 {
        let t = self.reveal.map_or(1.0, |at| (at.elapsed().as_secs_f32() / REVEAL_SECONDS).clamp(0.0, 1.0));
        1.0 - (1.0 - t).powi(3)
    }

    fn check_alerts(&mut self) {
        if !self.cfg.notifications { return; }
        let now = Utc::now();
        self.sent.retain(|(at, _)| *at > now.timestamp() - 86_400);
        for (prayer, reminder) in calc::due(now, self.cfg.city, self.cfg.method, self.cfg.reminder_minutes) {
            let key = (prayer.at.timestamp(), reminder);
            if self.sent.contains(&key) { continue; }
            self.sent.push(key);
            let name = tr(calc::NAMES[prayer.index]);
            let title = if reminder {
                trf("{} in {} min", &[&name, &self.cfg.reminder_minutes.min(30)])
            } else { trf("Prayer time: {}", &[&name]) };
            self.popups.push(PopupKind::Prayer { title, detail: format!("{} · {}", self.cfg.city.name(), prayer.at.format("%H:%M")) });
        }
    }
}

impl Panel for WorshipPanel {
    fn id(&self) -> PanelId { PanelId::Worship }

    fn on_open(&mut self, ctx: &mut Ctx) { self.follow(ctx); self.animate(); }

    fn on_close(&mut self, _ctx: &mut Ctx) { self.close_picker(); self.reveal = None; }

    fn draw(&mut self, p: &mut Painter, area: RectF, hits: &mut Vec<HitRegion>) {
        if let Some(picker) = &self.picker {
            let mut regions = Vec::new();
            picker.draw(p, area, self.cfg.city, &mut regions);
            hits.extend(regions.into_iter().map(|(rect, action)| HitRegion { rect, action: Action::Worship(WorshipAction::CityPicker(action)), drag: false }));
            return;
        }
        let theme = p.theme.clone();
        let accent = if theme.text.0 > 128 { JADE } else { Rgba(0x16, 0x73, 0x63, 0xFF) };
        let Some(s) = calc::snapshot(Utc::now(), self.cfg.city, self.cfg.method) else {
            p.text(tr("Prayer times unavailable"), area, &style(14.0, 600, theme.text, Align::Center));
            return;
        };
        // Respect custom island height: two rows, a dashboard and five cards.
        let gap = 7.0;
        let cards_h = (area.h * 0.30).clamp(35.0, 57.0).min(area.h * 0.45);
        let main_h = (area.h - cards_h - gap).max(0.0);
        let main = RectF { h: main_h, ..area };
        p.round_rect(main, 15.0, alpha(theme.text, 0x10));
        let ring_side = (main_h - 14.0).min(area.w * 0.31).max(0.0);
        let ring = RectF { x: area.x + 8.0, y: area.y + (main_h - ring_side) / 2.0, w: ring_side, h: ring_side };
        if ring_side >= 42.0 {
            let (cx, cy) = (ring.x + ring.w / 2.0, ring.y + ring.h / 2.0);
            let r = ring_side / 2.0 - 5.0;
            p.stroke(&arc(cx, cy, r, 1.0), 5.0, alpha(theme.text, 0x25));
            p.stroke(&arc(cx, cy, r, s.fraction * self.progress()), 5.0, accent);
            let time = s.next.at.format("%H:%M").to_string();
            let icon = RectF { y: cy - ring_side * 0.29, h: ring_side * 0.22, ..ring };
            p.icon(GLYPH, icon, (ring_side * 0.15).clamp(10.0, 22.0), accent);
            p.text(&time, RectF { y: cy - 2.0, h: ring_side * 0.34, ..ring }, &TextStyle { mono: true, ..style((ring_side * 0.22).clamp(10.0, 24.0), 650, theme.text, Align::Center) });
        }
        let x = ring.x + ring.w + 12.0;
        let w = (area.x + area.w - x - 10.0).max(0.0);
        let col = RectF { x, y: main.y + 4.0, w, h: main_h - 8.0 };
        let line = col.h / 4.0;
        let text = |i: f32| RectF { y: col.y + line * i, h: line, ..col };
        p.text(tr("Next prayer"), text(0.0), &style(12.0_f32.min(line), 400, theme.subtext, Align::Left));
        p.text(tr(calc::NAMES[s.next.index]), text(1.0), &style(24.0_f32.min(line), 650, theme.text, Align::Left));
        p.text(&calc::clock(s.seconds), text(2.0), &TextStyle { mono: true, ..style(24.0_f32.min(line), 600, accent, Align::Left) });
        let (city, bell) = (RectF { w: (w - 28.0).max(0.0), ..text(3.0) }, RectF { x: x + w - 26.0, w: 26.0, ..text(3.0) });
        p.text(&format!("{} · {}  ›", self.cfg.city.name(), self.cfg.city.zone()), city, &style(11.0_f32.min(line), 500, theme.subtext, Align::Left));
        p.icon(if self.cfg.notifications { '\u{EA8F}' } else { '\u{E7ED}' }, bell, 14.0_f32.min(line), if self.cfg.notifications { accent } else { theme.subtext });
        hits.push(HitRegion { rect: city, action: Action::Worship(WorshipAction::OpenCity), drag: false });
        hits.push(HitRegion { rect: bell, action: Action::Worship(WorshipAction::ToggleNotifications), drag: false });
        let card_w = (area.w - gap * 4.0).max(0.0) / 5.0;
        for (i, prayer) in s.today.iter().enumerate() {
            let r = RectF { x: area.x + i as f32 * (card_w + gap), y: area.y + main_h + gap, w: card_w, h: cards_h };
            let active = prayer.at == s.next.at;
            p.round_rect(r, 9.0, if active { alpha(accent, 0x35) } else { alpha(theme.text, 0x10) });
            let color = if active { accent } else { theme.subtext };
            p.text(tr(calc::NAMES[i]), RectF { h: cards_h * 0.46, ..r }, &style(11.5_f32.min(cards_h * 0.42), 500, color, Align::Center));
            p.text(&prayer.at.format("%H:%M").to_string(), RectF { y: r.y + cards_h * 0.44, h: cards_h * 0.53, ..r }, &TextStyle { mono: true, ..style(15.0_f32.min(cards_h * 0.45), 650, if active { accent } else { theme.text }, Align::Center) });
        }
    }

    fn on_action(&mut self, a: &Action, ctx: &mut Ctx) -> bool {
        let Action::Worship(a) = a else { return false; };
        match a {
            WorshipAction::OpenCity => {
                let mut picker = Picker::new(self.cfg.city);
                picker.field.focus(ctx.hwnd);
                self.picker = Some(picker);
            }
            WorshipAction::CityPicker(action) => {
                let outcome = self.picker.as_mut().map_or(Outcome::Nothing, |picker| picker.on_action(*action, ctx.hwnd));
                return self.picker_outcome(outcome);
            }
            WorshipAction::ToggleNotifications => {
                let on = !self.cfg.notifications;
                match save_key("worship", "notifications", if on { "true" } else { "false" }) {
                    Ok(_) => self.cfg.notifications = on,
                    Err(e) => self.popups.push(PopupKind::Error(e.to_string())),
                }
            }
        }
        true
    }

    fn field(&mut self) -> Option<&mut crate::ui::field::Field> {
        self.picker.as_mut().map(|picker| &mut picker.field)
    }

    fn on_char(&mut self, c: char, ctx: &mut Ctx) -> bool {
        let outcome = self.picker.as_mut().map_or(Outcome::Nothing, |picker| picker.on_char(c, ctx.hwnd, self.cfg.city));
        self.picker_outcome(outcome)
    }

    fn on_key(&mut self, key: VIRTUAL_KEY, _ctx: &mut Ctx) -> bool {
        self.picker.as_mut().is_some_and(|picker| picker.on_key(key))
    }

    fn on_wheel(&mut self, delta: i32) -> bool {
        delta != 0 && self.picker.as_mut().is_some_and(|picker| picker.wheel(delta))
    }

    fn holds_open(&self) -> bool {
        self.picker.as_ref().is_some_and(|picker| picker.field.has_keyboard())
    }

    fn on_event(&mut self, e: &AppEvent, ctx: &mut Ctx) -> bool {
        match e {
            AppEvent::ConfigChanged => { self.follow(ctx); true }
            AppEvent::WorshipTick => { self.check_alerts(); false }
            _ => false,
        }
    }

    fn tick_ms(&self) -> Option<u32> {
        Some(if self.progress() < 1.0 { 32 } else { 1000 })
    }

    fn countdown(&self) -> Option<String> {
        if !self.cfg.countdown { return None; }
        let s = calc::snapshot(Utc::now(), self.cfg.city, self.cfg.method)?;
        Some(format!("{} {}", tr(calc::NAMES[s.next.index]), calc::clock(s.seconds)))
    }

    fn take_popups(&mut self) -> Vec<PopupKind> { std::mem::take(&mut self.popups) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "renders the native dashboard to an image"]
    fn picture_worship() {
        let mut panel = WorshipPanel::default();
        crate::ui::painter::shot::tab(PanelId::Worship, |p, area, hits| panel.draw(p, area, hits));
    }
}
