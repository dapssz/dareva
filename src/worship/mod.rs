//! DAREVA Worship — offline prayer estimates and a native island panel.

pub mod calc;
pub mod panel;

use serde::Deserialize;

mod locations;
pub mod picker;

/// The bundled catalogue is immutable: keep a small copyable index in the
/// config and use its persistent key (not its position) in TOML.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct City(usize);

struct Location {
    key: &'static str,
    code: &'static str,
    name: &'static str,
    capital: &'static str,
    province: &'static str,
    lat: f64,
    lon: f64,
    zone: i32,
}

impl City {
    pub const JAKARTA: Self = Self(0);

    pub fn all() -> impl Iterator<Item = Self> {
        (0..locations::LOCATIONS.len()).map(Self)
    }

    pub fn by_key(key: &str) -> Option<Self> {
        Self::all().find(|city| city.key().eq_ignore_ascii_case(key) || city.entry().code == key)
    }

    fn entry(self) -> &'static Location { &locations::LOCATIONS[self.0] }

    pub fn key(self) -> &'static str { self.entry().key }
    pub fn label(self) -> &'static str { self.entry().name }
    pub fn name(self) -> &'static str {
        self.label().strip_prefix("Kota Administrasi ").or_else(|| self.label().strip_prefix("Kota ")).unwrap_or(self.label())
    }
    pub fn province(self) -> &'static str { self.entry().province }
    pub fn capital(self) -> &'static str { self.entry().capital }
    pub fn zone(self) -> &'static str {
        match self.entry().zone { 7 => "WIB", 8 => "WITA", _ => "WIT" }
    }
    /// Approximate administrative centre, east longitude, fixed UTC offset.
    pub fn coordinates(self) -> (f64, f64, i32) {
        let l = self.entry();
        (l.lat, l.lon, l.zone)
    }

    /// Search name, administrative capital, province, zone and ID. Prefer an
    /// exact city name to a similarly named kabupaten, then prefixes, then
    /// token matches. The current/legacy presets are first for an empty query.
    pub fn search(query: &str, current: Self) -> Vec<Self> {
        let query = normal(query);
        let query = match query.as_str() { "jogja" | "jogjakarta" => "yogyakarta", _ => query.as_str() };
        let tokens: Vec<&str> = query.split_whitespace().collect();
        let mut matches = Vec::new();
        for city in Self::all() {
            let name = normal(city.name());
            let label = normal(city.label());
            let capital = normal(city.capital());
            let province = normal(city.province());
            let code = normal(city.entry().code);
            let zone = city.zone().to_lowercase();
            let search = format!("{name} {label} {capital} {province} {code} {zone}");
            if matches!(query, "wib" | "wita" | "wit") && zone != query { continue; }
            let rank = if query.is_empty() {
                if city == current { 0 } else if !city.key().contains('.') { 1 } else { 2 }
            } else if name == query || label == query || code == query { 0 }
            else if capital == query && !city.label().starts_with("Kabupaten") { 0 }
            else if label.starts_with(query) || name.starts_with(query) || capital.starts_with(query) { 1 }
            else if tokens.iter().all(|t| search.split_whitespace().any(|w| w.starts_with(t))) { 2 }
            else if tokens.iter().all(|t| search.contains(t)) { 3 }
            else { continue; };
            matches.push((rank, city != current, label, city));
        }
        matches.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
        matches.into_iter().map(|x| x.3).collect()
    }
}

fn normal(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>()
        .split_whitespace().collect::<Vec<_>>().join(" ")
}

impl<'de> Deserialize<'de> for City {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let key = String::deserialize(d)?;
        Self::by_key(&key).ok_or_else(|| serde::de::Error::custom(format!("unknown prayer city: {key}")))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    Indonesia,
    Mwl,
    Isna,
}

impl Method {
    pub fn key(self) -> &'static str {
        match self { Self::Indonesia => "indonesia", Self::Mwl => "mwl", Self::Isna => "isna" }
    }

    /// Fajr and Isha solar depression in degrees; not official timetables.
    pub fn angles(self) -> (f64, f64) {
        match self { Self::Indonesia => (20.0, 18.0), Self::Mwl => (18.0, 17.0), Self::Isna => (15.0, 15.0) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorshipCfg {
    pub city: City,
    pub method: Method,
    pub countdown: bool,
    pub notifications: bool,
    pub reminder_minutes: u32,
}

impl Default for WorshipCfg {
    fn default() -> Self {
        // A visible preview, but explicitly opt in to alerts after choosing a city.
        Self { city: City::JAKARTA, method: Method::Indonesia, countdown: true, notifications: false, reminder_minutes: 10 }
    }
}

#[cfg(test)]
mod city_tests {
    use super::*;
    #[test]
    fn full_catalogue_has_valid_unique_keys_and_all_three_timezones() {
        let cities: Vec<_> = City::all().collect();
        assert_eq!(cities.len(), 515);
        let mut keys = std::collections::HashSet::new();
        let mut provinces = std::collections::HashSet::new();
        let mut zones = std::collections::HashSet::new();
        for c in cities {
            let (lat, lon, zone) = c.coordinates();
            assert!((-12.0..=7.0).contains(&lat) && (94.0..=142.0).contains(&lon));
            assert!(keys.insert(c.key()));
            provinces.insert(c.province());
            zones.insert(zone);
            assert_eq!(City::by_key(c.key()), Some(c));
        }
        assert_eq!(zones.len(), 3);
        assert_eq!(provinces.len(), 38);
    }
    #[test]
    fn search_prefers_exact_names_and_accepts_capitals_zones_and_legacy_keys() {
        let search = |q| City::search(q, City::JAKARTA);
        assert_eq!(search("")[0], City::JAKARTA);
        assert_eq!(search("bAnDuNg")[0], City::by_key("bandung").unwrap());
        assert_eq!(search("Kota Batam")[0].label(), "Kota Batam");
        assert_eq!(search("cibinong")[0].label(), "Kabupaten Bogor");
        assert_eq!(search("bogor jawa barat")[0].province(), "Jawa Barat");
        assert_eq!(search("jogja")[0].key(), "yogyakarta");
        assert_eq!(search("93.04")[0].entry().code, "93.04");
        assert!(search("zzzzzzzzz").is_empty());
        for key in ["jakarta", "bandung", "surabaya", "yogyakarta", "medan", "banjarmasin", "makassar", "denpasar", "jayapura"] {
            let cfg: WorshipCfg = toml::from_str(&format!("city = \"{key}\"")).unwrap();
            assert_eq!(cfg.city.key(), key);
        }
        let cfg: WorshipCfg = toml::from_str("city = \"21.71\"").unwrap();
        assert_eq!(cfg.city.name(), "Batam");
    }
}
