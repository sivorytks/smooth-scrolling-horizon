// SPDX-License-Identifier: GPL-3.0-only
pub use smooth_scrolling_core::settings;
#[path = "../src/setting_controls.rs"]
mod setting_controls;

use setting_controls::{Control, FIELDS};
use std::collections::BTreeSet;

#[test]
fn defaults_and_slider_units_are_valid_for_every_registered_control() {
    let mut keys = BTreeSet::new();
    let settings = settings::Settings::default();
    for field in FIELDS {
        assert!(!field.group.is_empty() && !field.name.is_empty());
        assert!(keys.insert(field.key));
        if let Control::Range { max, step, read } = field.control {
            let (units, _) = field.display_units();
            assert_eq!(step * units, 1.0, "{}", field.key);
            let raw = field.host_raw(settings).parse::<f64>().unwrap();
            assert!(raw >= 0.0 && raw <= max * units);
            assert!((raw / units - read(settings)).abs() < 1e-6, "{}", field.key);
        }
    }
    assert_eq!(keys.len(), 33);
}

#[test]
fn time_slider_round_trips_twenty_milliseconds_as_seconds() {
    let field = FIELDS.iter().find(|f| f.key == "touchpad_time_threshold_seconds").unwrap();
    assert_eq!(field.host_raw(settings::Settings::default()), "20");
    let (scale, unit) = field.display_units();
    assert_eq!(unit, " (ms)");
    assert_eq!(31.0 / scale, 0.031);
}
