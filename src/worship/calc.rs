//! Approximate solar prayer times, calculated locally. NOAA fractional-year
//! solar declination/equation of time; standard (shadow factor 1) Asr.
//! https://gml.noaa.gov/grad/solcalc/solareqns.PDF

use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, TimeZone, Utc};
use super::{City, Method};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prayer {
    pub index: usize,
    pub at: DateTime<FixedOffset>,
}

pub const NAMES: [&str; 5] = [k!("Fajr"), k!("Dhuhr"), k!("Asr"), k!("Maghrib"), k!("Isha")];

pub fn offset(city: City) -> FixedOffset {
    FixedOffset::east_opt(city.coordinates().2 * 3600).expect("valid city offset")
}

/// The solar angle converted to minutes away from local solar noon.
fn hour_angle(lat: f64, decl: f64, altitude: f64) -> Option<f64> {
    let x = (altitude.sin() - lat.sin() * decl.sin()) / (lat.cos() * decl.cos());
    (-1.0..=1.0).contains(&x).then(|| x.acos().to_degrees() * 4.0)
}

pub fn day(date: NaiveDate, city: City, method: Method) -> Option<[Prayer; 5]> {
    let (lat, lon, zone) = city.coordinates();
    let lat = lat.to_radians();
    let days = if date.leap_year() { 366.0 } else { 365.0 };
    let g = std::f64::consts::TAU / days * f64::from(date.ordinal0());
    let eq = 229.18 * (0.000075 + 0.001868 * g.cos() - 0.032077 * g.sin()
        - 0.014615 * (2.0 * g).cos() - 0.040849 * (2.0 * g).sin());
    let decl = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin()
        - 0.006758 * (2.0 * g).cos() + 0.000907 * (2.0 * g).sin()
        - 0.002697 * (3.0 * g).cos() + 0.00148 * (3.0 * g).sin();
    let noon = 720.0 - 4.0 * lon - eq + f64::from(zone) * 60.0;
    let (fajr, isha) = method.angles();
    let asr = (1.0 / (1.0 + (lat - decl).abs().tan())).atan();
    let minutes = [
        noon - hour_angle(lat, decl, -fajr.to_radians())?,
        noon + 2.0,
        noon + hour_angle(lat, decl, asr)?,
        noon + hour_angle(lat, decl, -0.833_f64.to_radians())?,
        noon + hour_angle(lat, decl, -isha.to_radians())?,
    ];
    // Round to the displayed minute, and use that precise instant for alerts.
    let midnight = offset(city).from_local_datetime(&date.and_hms_opt(0, 0, 0)?).single()?;
    Some(std::array::from_fn(|index| Prayer { index, at: midnight + Duration::minutes(minutes[index].round() as i64) }))
}

pub struct Snapshot {
    pub today: [Prayer; 5],
    pub next: Prayer,
    pub seconds: i64,
    pub fraction: f32,
}

pub fn snapshot(now: DateTime<Utc>, city: City, method: Method) -> Option<Snapshot> {
    let now = now.with_timezone(&offset(city));
    let date = now.date_naive();
    let today = day(date, city, method)?;
    let next = match today.iter().find(|p| p.at > now) {
        Some(p) => *p,
        None => day(date.succ_opt()?, city, method)?[0],
    };
    let previous = match today.iter().rev().find(|p| p.at <= now) {
        Some(p) => *p,
        None => day(date.pred_opt()?, city, method)?[4],
    };
    let seconds = (next.at - now).num_seconds().max(0);
    let span = (next.at - previous.at).num_seconds().max(1);
    Some(Snapshot { today, next, seconds, fraction: (1.0 - seconds as f32 / span as f32).clamp(0.0, 1.0) })
}

pub fn clock(seconds: i64) -> String {
    let s = seconds.max(0);
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// Only recent alert edges, even after sleep or a wall-clock change. The
/// caller deduplicates by (prayer UTC instant, reminder or actual prayer).
pub fn due(now: DateTime<Utc>, city: City, method: Method, reminder: u32) -> Vec<(Prayer, bool)> {
    let local = now.with_timezone(&offset(city));
    let date = local.date_naive();
    let mut out = Vec::new();
    for d in [date.pred_opt(), Some(date), date.succ_opt()].into_iter().flatten() {
        if let Some(prayers) = day(d, city, method) {
            for prayer in prayers {
                let age = (local - prayer.at).num_seconds();
                if (0..30).contains(&age) { out.push((prayer, false)); }
                let lead = i64::from(reminder.min(30)) * 60;
                if lead > 0 && (0..30).contains(&(age + lead)) { out.push((prayer, true)); }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date() -> NaiveDate { NaiveDate::from_ymd_opt(2027, 1, 2).unwrap() }

    #[test]
    fn every_city_and_method_has_five_ordered_times() {
        for city in City::all() {
            for method in [Method::Indonesia, Method::Mwl, Method::Isna] {
                for d in [date(), NaiveDate::from_ymd_opt(2027, 3, 20).unwrap(), NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(), NaiveDate::from_ymd_opt(2027, 12, 21).unwrap(), NaiveDate::from_ymd_opt(2028, 2, 29).unwrap()] {
                    let p = day(d, city, method).unwrap();
                    assert!(p.windows(2).all(|w| w[0].at < w[1].at), "{} {d} {method:?}", city.label());
                    assert!(p.iter().all(|p| p.at.date_naive() == d));
                    assert!(p.iter().all(|p| *p.at.offset() == offset(city)));
                }
            }
        }
    }

    #[test]
    fn countdown_rolls_over_after_isha_and_uses_city_timezone() {
        let city = City::by_key("makassar").unwrap();
        let now = offset(city).from_local_datetime(&date().and_hms_opt(23, 30, 0).unwrap()).unwrap().with_timezone(&Utc);
        let s = snapshot(now, city, Method::Indonesia).unwrap();
        assert_eq!(s.next.index, 0);
        assert_eq!(s.next.at.date_naive(), date().succ_opt().unwrap());
        assert!((0.0..=1.0).contains(&s.fraction));
        assert!(s.seconds > 0);
    }

    #[test]
    fn reminders_and_prayer_events_are_separate_and_expire() {
        let p = day(date(), City::JAKARTA, Method::Indonesia).unwrap()[1];
        let time = p.at.with_timezone(&Utc);
        assert_eq!(due(time - Duration::minutes(10), City::JAKARTA, Method::Indonesia, 10), vec![(p, true)]);
        assert_eq!(due(time, City::JAKARTA, Method::Indonesia, 10), vec![(p, false)]);
        assert!(due(time + Duration::minutes(2), City::JAKARTA, Method::Indonesia, 10).is_empty());
        assert_eq!(clock(9355), "02:35:55");
    }
}
