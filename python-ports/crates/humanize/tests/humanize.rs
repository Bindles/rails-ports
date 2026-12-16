use humanize::{apnumber, intcomma, intword, naturaldelta, naturalsize, naturaltime, ordinal};

#[test]
fn intcomma_groups_thousands() {
    assert_eq!(intcomma(0), "0");
    assert_eq!(intcomma(1), "1");
    assert_eq!(intcomma(42), "42");
    assert_eq!(intcomma(999), "999");
    assert_eq!(intcomma(1_000), "1,000");
    assert_eq!(intcomma(12_345), "12,345");
    assert_eq!(intcomma(123_456), "123,456");
    assert_eq!(intcomma(1_000_000), "1,000,000");
    assert_eq!(intcomma(1_234_567), "1,234,567");
    assert_eq!(intcomma(1_234_567_890), "1,234,567,890");
    assert_eq!(intcomma(-1), "-1");
    assert_eq!(intcomma(-999), "-999");
    assert_eq!(intcomma(-1_000), "-1,000");
    assert_eq!(intcomma(-1234), "-1,234");
    assert_eq!(intcomma(-123_456_789), "-123,456,789");
    assert_eq!(intcomma(i64::MAX), "9,223,372,036,854,775,807");
    assert_eq!(intcomma(i64::MIN), "-9,223,372,036,854,775,808");
}

#[test]
fn intword_uses_pinned_scale_names() {
    assert_eq!(intword(0), "0");
    assert_eq!(intword(100), "100");
    assert_eq!(intword(-100), "-100");
    assert_eq!(intword(999), "999");
    assert_eq!(intword(-999), "-999");
    assert_eq!(intword(1_234), "1.2 thousand");
    assert_eq!(intword(1_000), "1.0 thousand");
    assert_eq!(intword(1_500), "1.5 thousand");
    assert_eq!(intword(12_345), "12.3 thousand");
    assert_eq!(intword(1_000_000), "1.0 million");
    assert_eq!(intword(1_234_567), "1.2 million");
    assert_eq!(intword(-2_500_000), "-2.5 million");
    assert_eq!(intword(1_000_000_000), "1.0 billion");
    assert_eq!(intword(2_500_000_000), "2.5 billion");
    assert_eq!(intword(1_000_000_000_000), "1.0 trillion");
    assert_eq!(intword(1_000_000_000_000_000), "1.0 quadrillion");
    assert_eq!(intword(1_000_000_000_000_000_000), "1.0 quintillion");
}

#[test]
fn intword_rounds_half_away_from_zero() {
    assert_eq!(intword(1_250_000), "1.3 million");
    assert_eq!(intword(-1_250_000), "-1.3 million");
    assert_eq!(intword(1_350), "1.4 thousand");
    assert_eq!(intword(1_450), "1.5 thousand");
    assert_eq!(intword(1_049), "1.0 thousand");
    assert_eq!(intword(1_050), "1.1 thousand");
    assert_eq!(intword(2_500_000), "2.5 million");
}

#[test]
fn intword_rounding_rolls_over_to_next_scale() {
    assert_eq!(intword(999_949), "999.9 thousand");
    assert_eq!(intword(999_950), "1.0 million");
    assert_eq!(intword(999_999), "1.0 million");
    assert_eq!(intword(-999_999), "-1.0 million");
    assert_eq!(intword(999_999_999_999_999_999), "1.0 quintillion");
}

#[test]
fn intword_handles_i64_extremes() {
    assert_eq!(intword(i64::MAX), "9.2 quintillion");
    assert_eq!(intword(i64::MIN), "-9.2 quintillion");
}

#[test]
fn ordinal_uses_english_suffixes() {
    assert_eq!(ordinal(0), "0th");
    assert_eq!(ordinal(1), "1st");
    assert_eq!(ordinal(2), "2nd");
    assert_eq!(ordinal(3), "3rd");
    assert_eq!(ordinal(4), "4th");
    assert_eq!(ordinal(5), "5th");
    assert_eq!(ordinal(10), "10th");
    assert_eq!(ordinal(11), "11th");
    assert_eq!(ordinal(12), "12th");
    assert_eq!(ordinal(13), "13th");
    assert_eq!(ordinal(14), "14th");
    assert_eq!(ordinal(20), "20th");
    assert_eq!(ordinal(21), "21st");
    assert_eq!(ordinal(22), "22nd");
    assert_eq!(ordinal(23), "23rd");
    assert_eq!(ordinal(24), "24th");
    assert_eq!(ordinal(100), "100th");
    assert_eq!(ordinal(101), "101st");
    assert_eq!(ordinal(111), "111th");
    assert_eq!(ordinal(112), "112th");
    assert_eq!(ordinal(113), "113th");
    assert_eq!(ordinal(121), "121st");
    assert_eq!(ordinal(1_234), "1234th");
}

#[test]
fn ordinal_handles_negative_values() {
    assert_eq!(ordinal(-1), "-1st");
    assert_eq!(ordinal(-2), "-2nd");
    assert_eq!(ordinal(-3), "-3rd");
    assert_eq!(ordinal(-4), "-4th");
    assert_eq!(ordinal(-11), "-11th");
    assert_eq!(ordinal(-12), "-12th");
    assert_eq!(ordinal(-13), "-13th");
    assert_eq!(ordinal(-21), "-21st");
    assert_eq!(ordinal(-101), "-101st");
    assert_eq!(ordinal(-111), "-111th");
}

#[test]
fn apnumber_spells_out_zero_to_nine() {
    assert_eq!(apnumber(0), "zero");
    assert_eq!(apnumber(1), "one");
    assert_eq!(apnumber(2), "two");
    assert_eq!(apnumber(3), "three");
    assert_eq!(apnumber(4), "four");
    assert_eq!(apnumber(5), "five");
    assert_eq!(apnumber(6), "six");
    assert_eq!(apnumber(7), "seven");
    assert_eq!(apnumber(8), "eight");
    assert_eq!(apnumber(9), "nine");
    assert_eq!(apnumber(10), "10");
    assert_eq!(apnumber(11), "11");
    assert_eq!(apnumber(100), "100");
    assert_eq!(apnumber(-1), "-1");
    assert_eq!(apnumber(i64::MAX), i64::MAX.to_string());
    assert_eq!(apnumber(i64::MIN), i64::MIN.to_string());
}

#[test]
fn naturalsize_decimal_units() {
    assert_eq!(naturalsize(0.0, false), "0 Bytes");
    assert_eq!(naturalsize(1.0, false), "1 Byte");
    assert_eq!(naturalsize(2.0, false), "2 Bytes");
    assert_eq!(naturalsize(999.0, false), "999 Bytes");
    assert_eq!(naturalsize(1_000.0, false), "1.0 kB");
    assert_eq!(naturalsize(1_024.0, false), "1.0 kB");
    assert_eq!(naturalsize(1_500.0, false), "1.5 kB");
    assert_eq!(naturalsize(1_000_000.0, false), "1.0 MB");
    assert_eq!(naturalsize(1_500_000.0, false), "1.5 MB");
    assert_eq!(naturalsize(2.5e9, false), "2.5 GB");
    assert_eq!(naturalsize(1.0e12, false), "1.0 TB");
    assert_eq!(naturalsize(1.0e15, false), "1.0 PB");
    assert_eq!(naturalsize(1.0e18, false), "1.0 EB");
    assert_eq!(naturalsize(1.0e21, false), "1.0 ZB");
    assert_eq!(naturalsize(1.0e24, false), "1.0 YB");
}

#[test]
fn naturalsize_binary_units() {
    assert_eq!(naturalsize(0.0, true), "0 Bytes");
    assert_eq!(naturalsize(1.0, true), "1 Byte");
    assert_eq!(naturalsize(1_023.0, true), "1023 Bytes");
    assert_eq!(naturalsize(1_024.0, true), "1.0 KiB");
    assert_eq!(naturalsize(1_500.0, true), "1.5 KiB");
    assert_eq!(naturalsize(1_048_576.0, true), "1.0 MiB");
    assert_eq!(naturalsize(1_572_864.0, true), "1.5 MiB");
    assert_eq!(naturalsize(1_073_741_824.0, true), "1.0 GiB");
    assert_eq!(naturalsize(1_099_511_627_776.0, true), "1.0 TiB");
    assert_eq!(naturalsize(1_125_899_906_842_624.0, true), "1.0 PiB");
    assert_eq!(naturalsize(1_152_921_504_606_846_976.0, true), "1.0 EiB");
    assert_eq!(naturalsize(1.0e21, true), "867.4 EiB");
    assert_eq!(
        naturalsize(1_208_925_819_614_629_174_706_176.0, true),
        "1.0 YiB"
    );
}

#[test]
fn naturalsize_negative_values() {
    assert_eq!(naturalsize(-1.0, false), "-1 Byte");
    assert_eq!(naturalsize(-2.0, false), "-2 Bytes");
    assert_eq!(naturalsize(-1_500.0, false), "-1.5 kB");
    assert_eq!(naturalsize(-1_024.0, true), "-1.0 KiB");
    assert_eq!(naturalsize(-0.0, false), "0 Bytes");
    assert_eq!(naturalsize(-0.4, false), "0 Bytes");
    assert_eq!(naturalsize(-999.0, false), "-999 Bytes");
}

#[test]
fn naturalsize_byte_rounding() {
    assert_eq!(naturalsize(0.4, false), "0 Bytes");
    assert_eq!(naturalsize(0.5, false), "1 Byte");
    assert_eq!(naturalsize(1.4, false), "1 Byte");
    assert_eq!(naturalsize(1.5, false), "2 Bytes");
    assert_eq!(naturalsize(999.4, false), "999 Bytes");
    assert_eq!(naturalsize(999.6, false), "1000 Bytes");
    assert_eq!(naturalsize(1_000.0, true), "1000 Bytes");
    assert_eq!(naturalsize(1_000_000.0, true), "976.6 KiB");
}

#[test]
fn naturalsize_rounding_ties_and_values_above_largest_unit() {
    // One decimal place uses round-half-to-even on exact binary ties.
    assert_eq!(naturalsize(1_250.0, false), "1.2 kB");
    assert_eq!(naturalsize(1_350.0, false), "1.4 kB");
    assert_eq!(naturalsize(1_250.0 * 1024.0, true), "1.2 MiB");
    // Values above YB / YiB keep the largest unit and grow numerically.
    assert_eq!(naturalsize(1.0e30, false), "1000000.0 YB");
    assert_eq!(naturalsize(1.0e30, true), "827180.6 YiB");
}

#[test]
fn naturalsize_non_finite_inputs_do_not_panic() {
    assert_eq!(naturalsize(f64::NAN, false), "NaN Bytes");
    assert_eq!(naturalsize(f64::INFINITY, false), "inf Bytes");
    assert_eq!(naturalsize(f64::NEG_INFINITY, true), "-inf Bytes");
}

#[test]
fn naturaldelta_seconds_range() {
    assert_eq!(naturaldelta(0.0), "0 seconds");
    assert_eq!(naturaldelta(0.4), "0 seconds");
    assert_eq!(naturaldelta(0.49), "0 seconds");
    assert_eq!(naturaldelta(0.5), "a second");
    assert_eq!(naturaldelta(0.6), "a second");
    assert_eq!(naturaldelta(1.0), "a second");
    assert_eq!(naturaldelta(1.4), "a second");
    assert_eq!(naturaldelta(1.5), "2 seconds");
    assert_eq!(naturaldelta(2.0), "2 seconds");
    assert_eq!(naturaldelta(45.0), "45 seconds");
    assert_eq!(naturaldelta(59.0), "59 seconds");
    assert_eq!(naturaldelta(59.4), "59 seconds");
    assert_eq!(naturaldelta(59.5), "a minute");
    assert_eq!(naturaldelta(-45.0), "45 seconds");
    assert_eq!(naturaldelta(-0.5), "a second");
}

#[test]
fn naturaldelta_minutes_range() {
    assert_eq!(naturaldelta(60.0), "a minute");
    assert_eq!(naturaldelta(89.0), "a minute");
    assert_eq!(naturaldelta(90.0), "a minute");
    assert_eq!(naturaldelta(119.0), "a minute");
    assert_eq!(naturaldelta(119.6), "2 minutes");
    assert_eq!(naturaldelta(120.0), "2 minutes");
    assert_eq!(naturaldelta(149.0), "2 minutes");
    assert_eq!(naturaldelta(150.0), "3 minutes");
    assert_eq!(naturaldelta(179.0), "3 minutes");
    assert_eq!(naturaldelta(900.0), "15 minutes");
    assert_eq!(naturaldelta(3_599.0), "60 minutes");
    assert_eq!(naturaldelta(-120.0), "2 minutes");
}

#[test]
fn naturaldelta_hours_and_days_range() {
    assert_eq!(naturaldelta(3_600.0), "an hour");
    assert_eq!(naturaldelta(5_399.0), "an hour");
    assert_eq!(naturaldelta(7_199.0), "an hour");
    assert_eq!(naturaldelta(7_200.0), "2 hours");
    assert_eq!(naturaldelta(9_000.0), "3 hours");
    assert_eq!(naturaldelta(86_399.0), "24 hours");
    assert_eq!(naturaldelta(86_400.0), "a day");
    assert_eq!(naturaldelta(129_600.0), "a day");
    assert_eq!(naturaldelta(172_799.0), "a day");
    assert_eq!(naturaldelta(259_200.0), "3 days");
    assert_eq!(naturaldelta(172_800.0), "2 days");
    assert_eq!(naturaldelta(216_000.0), "3 days");
    assert_eq!(naturaldelta(2_591_999.0), "30 days");
    assert_eq!(naturaldelta(-7_200.0), "2 hours");
    assert_eq!(naturaldelta(-86_400.0), "a day");
}

#[test]
fn naturaldelta_months_and_years_range() {
    assert_eq!(naturaldelta(2_592_000.0), "a month");
    assert_eq!(naturaldelta(3_800_000.0), "a month");
    assert_eq!(naturaldelta(3_888_000.0), "a month");
    assert_eq!(naturaldelta(4_000_000.0), "a month");
    assert_eq!(naturaldelta(5_183_999.0), "a month");
    assert_eq!(naturaldelta(5_184_000.0), "2 months");
    assert_eq!(naturaldelta(6_000_000.0), "2 months");
    assert_eq!(naturaldelta(31_535_999.0), "12 months");
    assert_eq!(naturaldelta(31_536_000.0), "a year");
    assert_eq!(naturaldelta(47_304_000.0), "a year");
    assert_eq!(naturaldelta(63_071_999.0), "a year");
    assert_eq!(naturaldelta(63_072_000.0), "2 years");
    assert_eq!(naturaldelta(78_840_000.0), "3 years");
    assert_eq!(naturaldelta(94_608_000.0), "3 years");
    assert_eq!(naturaldelta(1_000_000_000.0), "32 years");
    assert_eq!(naturaldelta(3_153_600_000.0), "100 years");
    assert_eq!(naturaldelta(-63_072_000.0), "2 years");
}

#[test]
fn naturaldelta_non_finite_inputs_do_not_panic() {
    assert_eq!(naturaldelta(f64::NAN), "0 seconds");
    assert_eq!(naturaldelta(f64::INFINITY), "0 seconds");
    assert_eq!(naturaldelta(f64::NEG_INFINITY), "0 seconds");
}

#[test]
fn naturaldelta_large_finite_values_do_not_saturate() {
    // Above the u64 year count, print the rounded floating-point count.
    assert_eq!(
        naturaldelta(31_536_000.0 * 2e19),
        "20000000000000000000 years"
    );
    assert_eq!(
        naturaldelta(1e40),
        "317097919837645883174160525426688 years"
    );
    assert_eq!(
        naturaldelta(f64::MAX),
        format!("{:.0} years", (f64::MAX / 31_536_000.0).round())
    );
}

#[test]
fn naturaltime_returns_now_under_one_second() {
    assert_eq!(naturaltime(0.0), "now");
    assert_eq!(naturaltime(0.4), "now");
    assert_eq!(naturaltime(-0.4), "now");
    assert_eq!(naturaltime(0.999), "now");
    assert_eq!(naturaltime(-0.999), "now");
    assert_eq!(naturaltime(-0.0), "now");
}

#[test]
fn naturaltime_future_and_past_phrases() {
    assert_eq!(naturaltime(1.0), "in a second");
    assert_eq!(naturaltime(-1.0), "a second ago");
    assert_eq!(naturaltime(60.0), "in a minute");
    assert_eq!(naturaltime(-60.0), "a minute ago");
    assert_eq!(naturaltime(90.0), "in a minute");
    assert_eq!(naturaltime(120.0), "in 2 minutes");
    assert_eq!(naturaltime(-120.0), "2 minutes ago");
    assert_eq!(naturaltime(3_600.0), "in an hour");
    assert_eq!(naturaltime(-3_600.0), "an hour ago");
    assert_eq!(naturaltime(7_200.0), "in 2 hours");
    assert_eq!(naturaltime(-7_200.0), "2 hours ago");
    assert_eq!(naturaltime(259_200.0), "in 3 days");
    assert_eq!(naturaltime(-259_200.0), "3 days ago");
    assert_eq!(naturaltime(2_592_000.0), "in a month");
    assert_eq!(naturaltime(-2_592_000.0), "a month ago");
    assert_eq!(naturaltime(5_184_000.0), "in 2 months");
    assert_eq!(naturaltime(31_536_000.0), "in a year");
    assert_eq!(naturaltime(-31_536_000.0), "a year ago");
    assert_eq!(naturaltime(63_072_000.0), "in 2 years");
    assert_eq!(naturaltime(-63_072_000.0), "2 years ago");
}

#[test]
fn naturaltime_non_finite_inputs_return_now() {
    assert_eq!(naturaltime(f64::NAN), "now");
    assert_eq!(naturaltime(f64::INFINITY), "now");
    assert_eq!(naturaltime(f64::NEG_INFINITY), "now");
}
