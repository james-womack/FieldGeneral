//! Exact numbers (13.10) and the worked examples in the rules.
use rules::numbers::{Fraction, Quarters, delay, round_damage};

const COOLDOWN: u32 = 12;

fn unit_delay(speed: u32, saved: u32, starting: u32) -> u32 {
    delay(COOLDOWN, speed, Fraction::new(1, 2), saved, starting)
}

#[test]
fn speed_80_saving_2_of_3_ap_waits_exactly_10_ticks() {
    // 64-bit floating point gives 11.
    assert_eq!(unit_delay(80, 2, 3), 10);
}

#[test]
fn building_delays_7_3() {
    let building = |saved| delay(COOLDOWN, 100, Fraction::new(1, 3), saved, 2);
    assert_eq!([building(0), building(1), building(2)], [12, 10, 8]);
}

#[test]
fn delay_examples_in_the_readme() {
    assert_eq!(unit_delay(100, 0, 2), 12);
    assert_eq!(unit_delay(150, 0, 2), 8);
    assert_eq!(unit_delay(100, 1, 2), 9);
}

#[test]
fn delay_rounds_up_once_and_is_at_least_1() {
    assert_eq!(unit_delay(100, 2, 2), 6);
    assert_eq!(unit_delay(75, 1, 3), 14); // 13 1/3
    assert_eq!(delay(1, 1000, Fraction::new(1, 2), 1, 1), 1);
    assert_eq!(delay(12, 100, Fraction::new(1, 1), 1, 1), 1);
}

#[test]
#[should_panic(expected = "saved AP")]
fn delay_refuses_more_ap_than_the_unit_has() {
    unit_delay(100, 3, 2);
}

#[test]
fn damage_rounds_once_with_halves_up() {
    let damage = |top, bottom| round_damage(Fraction::new(top, bottom));
    assert_eq!(damage(105, 2), 53);
    assert_eq!(damage(75, 2), 38);
    assert_eq!(damage(10_499, 1000), 10);
    assert_eq!(damage(3, 2), 2);
    assert_eq!(damage(40, 1), 40);
}

#[test]
fn positive_damage_deals_at_least_1_and_none_deals_0() {
    assert_eq!(round_damage(Fraction::new(1, 1000)), 1);
    assert_eq!(round_damage(Fraction::new(1, 2)), 1);
    assert_eq!(round_damage(Fraction::new(0, 7)), 0);
}

#[test]
fn modifiers_keep_full_precision_until_the_end() {
    // 35 × 75% × ½ × 75% = 9.84. Rounding at every step gives 11.
    let damage = Fraction::new(35, 1)
        .times(Fraction::percent(75))
        .times(Fraction::new(1, 2))
        .times(Fraction::percent(75));
    assert_eq!((damage.top(), damage.bottom()), (315, 32));
    assert_eq!(round_damage(damage), 10);
}

#[test]
fn quarters_are_exact() {
    let parse = |text| Quarters::parse(text).map(Quarters::quarters);
    assert_eq!(parse("0.5"), Some(2));
    assert_eq!(parse("0.75"), Some(3));
    assert_eq!(parse("1.5"), Some(6));
    assert_eq!(parse("1.50"), Some(6));
    assert_eq!(parse("3"), Some(12));
    for text in [
        "0.6",
        "1.125",
        "-1",
        "",
        ".",
        "1.",
        ".5",
        "1e2",
        "4294967296",
        "1073741824",
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
    assert_eq!(
        Quarters::from_quarters(6)
            .plus(Quarters::from_quarters(3))
            .quarters(),
        9
    );
}

#[test]
#[should_panic(expected = "number too large")]
fn movement_stops_on_overflow() {
    Quarters::from_quarters(u32::MAX).plus(Quarters::from_quarters(1));
}

#[test]
#[should_panic(expected = "number too large")]
fn damage_stops_on_overflow() {
    round_damage(Fraction::new(u128::MAX, 1));
}

#[test]
#[should_panic(expected = "number too large")]
fn fractions_stop_on_overflow() {
    Fraction::new(u128::MAX, 1).times(Fraction::new(2, 1));
}

#[test]
#[should_panic(expected = "number too large")]
fn delay_stops_on_overflow() {
    delay(u32::MAX, 1, Fraction::new(0, 1), 0, 1);
}

#[test]
#[should_panic]
fn plain_arithmetic_stops_on_overflow_in_every_build() {
    // `overflow-checks` in the root Cargo.toml keeps this true for release builds.
    let _ = std::hint::black_box(u32::MAX) + std::hint::black_box(1);
}
