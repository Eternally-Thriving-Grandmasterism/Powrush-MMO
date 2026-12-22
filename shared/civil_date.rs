//! Unix days to a Gregorian date (Howard Hinnant). No date crate.
//! An adult is 18 only after the birth month has fully passed.

pub fn civil_from_days(mut z: i64) -> (i32, u32, u32) {
    z += 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + i64::from(m <= 2)) as i32, m as u32, d as u32)
}

pub fn is_adult(today_y: i32, today_m: u32, birth_y: i32, birth_m: u32) -> bool {
    let dy = today_y - birth_y;
    dy > 18 || (dy == 18 && today_m > birth_m)
}

pub fn civil_today() -> Option<(i32, u32, u32)> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(civil_from_days((secs / 86_400) as i64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_match_known_civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(1), (1970, 1, 2));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(10957), (2000, 1, 1));
        assert_eq!(civil_from_days(11016), (2000, 2, 29));
    }

    /// Month before (adult at 18), same month (not), month after, future year, Dec→Jan.
    #[test]
    fn adult_only_after_the_birth_month() {
        let cases = [
            (2026, 6, 2008, 5, true),
            (2026, 6, 2008, 6, false),
            (2026, 6, 2008, 7, false),
            (2026, 6, 2027, 1, false),
            (2026, 1, 2008, 12, false),
            (2026, 1, 2007, 12, true),
            (2026, 12, 2008, 1, true),
            (2020, 3, 2024, 1, false),
        ];
        for (y, m, by, bm, want) in cases {
            assert_eq!(is_adult(y, m, by, bm), want, "{y}-{m} born {by}-{bm}");
        }
    }
    /// Test-only naive Gregorian reference: leap if /4, except /100, unless /400.
    fn cde_leap(y: i64) -> bool {
        (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
    }

    fn cde_month_len(y: i64, m: u32) -> u32 {
        match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if cde_leap(y) => 29,
            2 => 28,
            _ => unreachable!("month {m}"),
        }
    }

    fn cde_next(y: i64, m: u32, d: u32) -> (i64, u32, u32) {
        if d < cde_month_len(y, m) {
            (y, m, d + 1)
        } else if m < 12 {
            (y, m + 1, 1)
        } else {
            (y + 1, 1, 1)
        }
    }

    fn cde_prev(y: i64, m: u32, d: u32) -> (i64, u32, u32) {
        if d > 1 {
            (y, m, d - 1)
        } else if m > 1 {
            (y, m - 1, cde_month_len(y, m - 1))
        } else {
            (y - 1, 12, 31)
        }
    }

    fn cde_wide(t: (i64, u32, u32)) -> (i32, u32, u32) {
        (t.0 as i32, t.1, t.2)
    }

    /// cde1: a day-by-day walk two full 400-year eras each way from the epoch
    /// (1170-ish .. 2770-ish) agrees with the naive reference on every day.
    #[test]
    fn cde1_matches_naive_walk_two_eras_each_way() {
        const SPAN: i64 = 2 * 146_097;
        let mut fwd = (1970_i64, 1_u32, 1_u32);
        for z in 0..=SPAN {
            assert_eq!(civil_from_days(z), cde_wide(fwd), "day {z}");
            fwd = cde_next(fwd.0, fwd.1, fwd.2);
        }
        let mut back = (1970_i64, 1_u32, 1_u32);
        for z in (-SPAN..=0).rev() {
            assert_eq!(civil_from_days(z), cde_wide(back), "day {z}");
            back = cde_prev(back.0, back.1, back.2);
        }
    }

    /// cde2: the leap rule. Feb 29 exists in /4 years, in 2000 and 2400 (/400),
    /// and not in 1900, 2100, 2200, 2300 (/100) or in ordinary years.
    #[test]
    fn cde2_leap_rule_by_century() {
        assert_eq!(civil_from_days(-25509), (1900, 2, 28));
        assert_eq!(civil_from_days(-25508), (1900, 3, 1));
        assert_eq!(civil_from_days(11016), (2000, 2, 29));
        assert_eq!(civil_from_days(11017), (2000, 3, 1));
        assert_eq!(civil_from_days(47540), (2100, 2, 28));
        assert_eq!(civil_from_days(47541), (2100, 3, 1));
        assert_eq!(civil_from_days(157113), (2400, 2, 29));
        assert_eq!(civil_from_days(157114), (2400, 3, 1));
        for y in [1900_i64, 2100, 2200, 2300, 2023, 2025, 2026] {
            assert!(!cde_leap(y), "{y}");
        }
        for y in [1972_i64, 1996, 2000, 2004, 2024, 2028, 2400] {
            assert!(cde_leap(y), "{y}");
        }
        // Year length: 366 days only in leap years.
        for (start, y, len) in [(-25567_i64, 1900, 365), (10957, 2000, 366), (47482, 2100, 365), (19723, 2024, 366)] {
            assert_eq!(civil_from_days(start), (y, 1, 1));
            assert_eq!(civil_from_days(start + len - 1), (y, 12, 31));
            assert_eq!(civil_from_days(start + len), (y + 1, 1, 1));
        }
    }

    /// cde3: month-end and year rollovers in a common year (2023) and a leap year (2024).
    #[test]
    fn cde3_month_end_and_year_rollover() {
        // 2023-01-01 is day 19358.
        let jan1_2023 = 19358_i64;
        assert_eq!(civil_from_days(jan1_2023), (2023, 1, 1));
        assert_eq!(civil_from_days(jan1_2023 + 30), (2023, 1, 31));
        assert_eq!(civil_from_days(jan1_2023 + 31), (2023, 2, 1));
        assert_eq!(civil_from_days(jan1_2023 + 58), (2023, 2, 28));
        assert_eq!(civil_from_days(jan1_2023 + 59), (2023, 3, 1));
        assert_eq!(civil_from_days(19722), (2023, 12, 31));
        assert_eq!(civil_from_days(19723), (2024, 1, 1));
        let jan1_2024 = 19723_i64;
        assert_eq!(civil_from_days(jan1_2024 + 58), (2024, 2, 28));
        assert_eq!(civil_from_days(jan1_2024 + 59), (2024, 2, 29));
        assert_eq!(civil_from_days(jan1_2024 + 60), (2024, 3, 1));
        assert_eq!(civil_from_days(-365), (1969, 1, 1));
        assert_eq!(civil_from_days(-366), (1968, 12, 31));
    }

    /// cde4: known anchors (today's sprint date, the 32-bit seconds rollover day,
    /// the last 4-digit day, 0001-01-01).
    #[test]
    fn cde4_known_anchor_days() {
        assert_eq!(civil_from_days(20797), (2026, 12, 10));
        assert_eq!(civil_from_days(24855), (2038, 1, 19));
        assert_eq!(civil_from_days(2_932_896), (9999, 12, 31));
        assert_eq!(civil_from_days(2_932_897), (10000, 1, 1));
        assert_eq!(civil_from_days(-719_162), (1, 1, 1));
    }

    /// cde5: proleptic years at and before year 0 (year 0 is a leap year; the era
    /// split at 0000-03-01 is day -719468).
    #[test]
    fn cde5_proleptic_year_zero_and_negative_years() {
        assert_eq!(civil_from_days(-719_468), (0, 3, 1));
        assert_eq!(civil_from_days(-719_469), (0, 2, 29));
        assert_eq!(civil_from_days(-719_528), (0, 1, 1));
        assert_eq!(civil_from_days(-719_529), (-1, 12, 31));
        assert_eq!(civil_from_days(-719_893), (-1, 1, 1));
        assert_eq!(civil_from_days(-865_566), (-400, 2, 29));
        assert_eq!(civil_from_days(-2_472_632), (-4800, 3, 1));
    }

    /// cde6: shifting by one 400-year era (146097 days) shifts the year by exactly 400,
    /// on both sides of every era boundary.
    #[test]
    fn cde6_four_hundred_year_cycle() {
        for z in [-719_469_i64, -719_468, -1, 0, 11016, 11017, 47540, 157113, 2_932_896] {
            for k in [-3_i64, -1, 1, 3] {
                let (y, m, d) = civil_from_days(z);
                let (y2, m2, d2) = civil_from_days(z + k * 146_097);
                assert_eq!((y2 - y, m2, d2), ((k * 400) as i32, m, d), "z {z} k {k}");
            }
        }
    }

    /// cde7: DESIGN QUESTION, pinned as it is today. The i64 year is cast to i32 with
    /// `as`, so one day past i32::MAX-12-31 wraps to i32::MIN-01-01, and one day before
    /// i32::MIN-01-01 wraps to i32::MAX-12-31. Unreachable from `civil_today`.
    #[test]
    fn cde7_year_cast_wraps_at_i32_edges() {
        assert_eq!(civil_from_days(784_351_576_776), (i32::MAX, 12, 31));
        assert_eq!(civil_from_days(784_351_576_777), (i32::MIN, 1, 1));
        assert_eq!(civil_from_days(-784_353_015_833), (i32::MIN, 1, 1));
        assert_eq!(civil_from_days(-784_353_015_834), (i32::MAX, 12, 31));
    }

    /// cde8: `is_adult` boundaries. The day of month is not an input, so it is
    /// conservative by up to a month: born on the last of June 2008 is adult on
    /// 2026-07-01, and born on 2008-06-01 is still not adult on 2026-06-30.
    #[test]
    fn cde8_is_adult_month_granularity_and_leap_birthdays() {
        assert!(!is_adult(2026, 6, 2008, 6));
        assert!(is_adult(2026, 7, 2008, 6));
        // Feb 29 2008 birth: adult from March 2026, not in Feb 2026.
        assert!(!is_adult(2026, 2, 2008, 2));
        assert!(is_adult(2026, 3, 2008, 2));
        // Exactly 18 in December: never adult in that calendar year, adult next January.
        assert!(!is_adult(2026, 12, 2008, 12));
        assert!(is_adult(2027, 1, 2008, 12));
        // 17 years and 11 months is not adult; 19 years in any month is.
        assert!(!is_adult(2026, 12, 2009, 1));
        assert!(is_adult(2027, 1, 2008, 1));
        // Negative and year-0 births follow the same arithmetic.
        assert!(is_adult(19, 2, 0, 1));
        assert!(!is_adult(17, 12, -1, 12));
    }

    /// cde9: DESIGN QUESTION, pinned as it is today. `is_adult` does not check that
    /// months are 1..=12. Birth month 0 makes the 18th year count from January;
    /// birth month 13+ means the 18th year never counts, so adulthood starts at 19.
    #[test]
    fn cde9_is_adult_accepts_out_of_range_months() {
        assert!(is_adult(2026, 1, 2008, 0));
        assert!(!is_adult(2026, 12, 2008, 13));
        assert!(is_adult(2027, 1, 2008, 13));
        assert!(is_adult(2026, 13, 2008, 12));
        assert!(!is_adult(2026, 0, 2008, 0));
    }

    /// cde10: `civil_today` on a sane clock is Some, after the epoch, and its month
    /// and day are in range for that month.
    #[test]
    fn cde10_civil_today_is_in_range() {
        let (y, m, d) = civil_today().expect("clock after UNIX_EPOCH");
        assert!(y >= 1970, "{y}");
        assert!((1..=12).contains(&m), "{m}");
        assert!(d >= 1 && d <= cde_month_len(i64::from(y), m), "{y}-{m}-{d}");
    }
}
