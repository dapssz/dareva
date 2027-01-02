//! Shared local location search for the island and Settings.
use std::cell::Cell;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_DOWN, VK_UP, VK_NEXT, VK_PRIOR};
use crate::config::Rgba;
use crate::i18n::tr;
use crate::layout::RectF;
use crate::ui::field::Field;
use crate::ui::painter::{Align, Painter, TextStyle};
use super::City;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerAction { Focus, Close, Choose(City), Previous, Next }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Changed, Choose(City), Close, Nothing }

pub struct Picker {
    pub field: Field,
    results: Vec<City>,
    cursor: usize,
    // The shared drawing layout records how many results fit, so keyboard and
    // page buttons follow the exact same pages at every island/window size.
    page_size: Cell<usize>,
}

fn tint(c: Rgba, a: u8) -> Rgba { Rgba(c.0, c.1, c.2, a) }
fn st(size: f32, weight: u16, color: Rgba) -> TextStyle {
    TextStyle { size, weight, color, ellipsis: true, ..TextStyle::default() }
}

impl Picker {
    pub fn new(current: City) -> Self {
        Self { field: Field::default(), results: City::search("", current), cursor: 0, page_size: Cell::new(1) }
    }

    fn refresh(&mut self, current: City) {
        self.results = City::search(&self.field.text, current);
        self.cursor = 0;
    }

    fn step(&mut self, by: isize) -> bool {
        let next = self.cursor.saturating_add_signed(by).min(self.results.len().saturating_sub(1));
        if next == self.cursor { return false; }
        self.cursor = next;
        true
    }

    pub fn on_action(&mut self, a: PickerAction, hwnd: HWND) -> Outcome {
        match a {
            PickerAction::Focus => { self.field.focus(hwnd); Outcome::Changed }
            PickerAction::Close => Outcome::Close,
            PickerAction::Choose(city) if self.results.contains(&city) => Outcome::Choose(city),
            PickerAction::Choose(_) => Outcome::Nothing,
            PickerAction::Previous => if self.step(-(self.page_size.get() as isize)) { Outcome::Changed } else { Outcome::Nothing },
            PickerAction::Next => if self.step(self.page_size.get() as isize) { Outcome::Changed } else { Outcome::Nothing },
        }
    }

    pub fn on_char(&mut self, c: char, hwnd: HWND, current: City) -> Outcome {
        match c {
            '\r' | '\n' => self.results.get(self.cursor).copied().map(Outcome::Choose).unwrap_or(Outcome::Nothing),
            '\u{1b}' => Outcome::Close,
            _ => {
                let old = self.field.text.clone();
                let selected = self.field.all_selected();
                self.field.on_char(c, hwnd);
                if old != self.field.text { self.refresh(current); Outcome::Changed }
                else if selected != self.field.all_selected() { Outcome::Changed }
                else { Outcome::Nothing }
            }
        }
    }

    pub fn on_key(&mut self, key: VIRTUAL_KEY) -> bool {
        match key {
            VK_UP => self.step(-1), VK_DOWN => self.step(1),
            VK_PRIOR => self.step(-(self.page_size.get() as isize)), VK_NEXT => self.step(self.page_size.get() as isize),
            _ => false,
        }
    }

    pub fn wheel(&mut self, delta: i32) -> bool { self.step(if delta > 0 { -1 } else { 1 }) }

    /// The whole picker fits inside the provided body, even after resizing.
    /// Result hits use City identities, never transient row indexes.
    pub fn draw(&self, p: &mut Painter, area: RectF, current: City, hits: &mut Vec<(RectF, PickerAction)>) {
        let theme = p.theme.clone();
        let fg = theme.text;
        let sub = theme.subtext;
        let accent = theme.accent;
        let bar_h = 32.0_f32.min(area.h * 0.34);
        let gap = 4.0;
        let close = RectF { w: bar_h, h: bar_h, ..area };
        p.round_rect(close, 8.0, tint(fg, 0x10));
        p.icon('\u{E72B}', close, 13.0, sub);
        hits.push((close, PickerAction::Close));
        let bar = RectF { x: area.x + bar_h + gap, w: (area.w - bar_h - gap).max(0.0), h: bar_h, ..area };
        p.round_rect(bar, 9.0, tint(fg, if self.field.active() { 0x20 } else { 0x12 }));
        p.icon('\u{E721}', RectF { w: 32.0, ..bar }, 14.0, sub);
        let field = RectF { x: bar.x + 34.0, w: (bar.w - 42.0).max(0.0), ..bar };
        self.field.draw(p, field, tr("Search"), 14.0);
        if self.field.active() && self.field.text.is_empty() {
            p.text(tr("Search"), RectF { x: field.x + 9.0, w: (field.w - 9.0).max(0.0), ..field }, &st(14.0, 400, sub));
        }
        hits.push((bar, PickerAction::Focus));
        let footer_h = 23.0_f32.min(area.h * 0.22);
        let list_h = (area.h - bar_h - footer_h - 2.0 * gap).max(0.0);
        if list_h < 15.0 { return; }
        let rows = ((list_h / 34.0).floor() as usize).max(1).min(6);
        self.page_size.set(rows);
        let row_h = list_h / rows as f32;
        let start = self.cursor / rows * rows;
        let end = (start + rows).min(self.results.len());
        let list = RectF { y: area.y + bar_h + gap, h: list_h, ..area };
        if self.results.is_empty() {
            p.text(tr("No matches"), list, &TextStyle { align: Align::Center, ..st(13.0, 400, sub) });
        }
        for (i, city) in self.results.iter().enumerate().skip(start).take(rows) {
            let r = RectF { y: list.y + (i - start) as f32 * row_h, h: (row_h - 2.0).max(1.0), ..list };
            let active = i == self.cursor;
            p.round_rect(r, 7.0, tint(if active { accent } else { fg }, if active { 0x30 } else { 0x0A }));
            let words = RectF { x: r.x + 10.0, w: (r.w - 42.0).max(0.0), ..r };
            let detail = if city.capital().is_empty() || city.name() == city.capital() {
                format!("{} · {}", city.province(), city.zone())
            } else {
                format!("{} · {} · {}", city.capital(), city.province(), city.zone())
            };
            let name_h = r.h * 0.55;
            p.text(city.label(), RectF { h: name_h, ..words }, &st(13.0_f32.min(name_h), 600, if active { accent } else { fg }));
            p.text(&detail, RectF { y: r.y + name_h, h: r.h - name_h, ..words }, &st(10.5_f32.min(r.h - name_h), 400, sub));
            if *city == current {
                p.icon('\u{E73E}', RectF { x: r.x + r.w - 30.0, w: 24.0, ..r }, 13.0, accent);
            }
            hits.push((r, PickerAction::Choose(*city)));
        }
        let footer = RectF { y: area.y + area.h - footer_h, h: footer_h, ..area };
        let left = RectF { w: 40.0, ..footer };
        let right = RectF { x: footer.x + footer.w - 40.0, w: 40.0, ..footer };
        if start > 0 {
            p.round_rect(left, 6.0, tint(fg, 0x12));
            p.icon('\u{E76B}', left, 12.0, sub);
            hits.push((left, PickerAction::Previous));
        }
        if end < self.results.len() {
            p.round_rect(right, 6.0, tint(fg, 0x12));
            p.icon('\u{E76C}', right, 12.0, sub);
            hits.push((right, PickerAction::Next));
        }
        let count = if self.results.is_empty() { "0".into() } else { format!("{}–{} / {}", start + 1, end, self.results.len()) };
        p.text(&count, RectF { x: footer.x + 42.0, w: (footer.w - 84.0).max(0.0), ..footer }, &TextStyle { align: Align::Center, ..st(11.0, 400, sub) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_selection_and_page_navigation_follow_identity() {
        let mut picker = Picker::new(City::JAKARTA);
        picker.field.text = "Bandung".into();
        picker.refresh(City::JAKARTA);
        assert_eq!(picker.results[0].key(), "bandung");
        assert!(picker.step(1));
        assert_ne!(picker.results[picker.cursor].key(), "bandung");
        assert!(picker.step(-1));
        picker.field.text = "zzzzzzz".into();
        picker.refresh(City::JAKARTA);
        assert!(!picker.step(1));
        assert!(picker.results.is_empty());
    }
}
