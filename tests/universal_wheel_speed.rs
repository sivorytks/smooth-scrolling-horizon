// SPDX-License-Identifier: GPL-3.0-only

use smooth_scrolling_core::{
    entry_list::{EntryListMotion, EntryListSettings, WheelResult},
    universal_scroll::{ContainerKey, ScrollDomain, UniversalScrollPool, UniversalSettings},
};
use std::time::{Duration, Instant};

#[test]
fn shared_options_wheel_matches_classic_distance_and_easing() {
    let settings = EntryListSettings::default();
    let universal = UniversalSettings::default();
    let key = ContainerKey::new(1, 1, 0);
    let start = Instant::now();

    for fps in [30, 60, 144] {
        let mut classic = EntryListMotion::default();
        let mut pool = UniversalScrollPool::<1>::new();
        let mut offset = 0.0;
        let dt = Duration::from_secs_f64(1.0 / f64::from(fps));
        // Four rapid wheel events arrive before the first animated frame.
        for index in 0..4 {
            let capture = pool
                .begin_input(key, offset, 0.0, 500.0, false, true, ScrollDomain::Mods,
                    false, universal, settings.smoothness_percent)
                .unwrap();
            assert_eq!(capture.working, f64::from(index) * 30.0);
            let amount = universal.wheel_amount(-1.0, settings.pixels_per_notch, 18.0);
            let accepted = capture.working - f64::from(amount * 18.0);
            offset = pool.end_input(capture, accepted, false, false, universal,
                settings.smoothness_percent).0;
            classic.wheel(0.0, 500.0, -1.0, false, settings, |at| WheelResult {
                offset: at + 18.0,
                handled: true,
            });
        }
        // Initialize the universal frame clock at the event, then compare offsets.
        pool.frame(key, offset, 0.0, 500.0, false, true, ScrollDomain::Mods,
            start, universal, settings.smoothness_percent);
        let mut first_settled = None;
        for frame in 1..=fps {
            offset = pool.frame(key, offset, 0.0, 500.0, false, true, ScrollDomain::Mods,
                start + dt * frame as u32, universal, settings.smoothness_percent);
            assert_eq!(Some(offset), classic.frame(dt.as_secs_f32() * 20.0, 500.0, settings));
            if offset == 120.0 && first_settled.is_none() {
                first_settled = Some((dt * frame as u32).as_millis());
            }
        }
        assert_eq!(offset, 120.0);
        assert!((390..=425).contains(&first_settled.unwrap()));
    }
}

#[test]
fn wheel_speed_applies_once_and_zero_entry_speed_keeps_host_units() {
    let faster = UniversalSettings { speed_percent: 150.0, ..UniversalSettings::default() };
    assert_eq!(faster.wheel_amount(-2.0, 24.0, 18.0) * 18.0, -72.0);
    assert_eq!(faster.wheel_amount(1.0, 0.0, 18.0) * 18.0, 27.0);
    assert_eq!(UniversalSettings::default().wheel_amount(1.0, 0.0, 18.0), 1.0);
}
