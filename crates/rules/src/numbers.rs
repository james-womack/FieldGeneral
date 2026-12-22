//! Exact numbers (13.10). Whole numbers only, and every calculation stops on overflow.

use serde::{Deserialize, Serialize};

const OVERFLOW: &str = "number too large";

/// Movement points, counted in quarters.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Quarters(u32);

impl Quarters {
    pub const fn from_quarters(quarters: u32) -> Self {
        Self(quarters)
    }

    /// Reads plain decimal text such as `0.75`. `None` if it is not a whole number of quarters.
    pub fn parse(text: &str) -> Option<Self> {
        let (whole, part) = text.split_once('.').unwrap_or((text, "0"));
        let digits =
            |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        if !digits(whole) || !digits(part) {
            return None;
        }
        let quarters = match part.trim_end_matches('0') {
            "" => 0,
            "25" => 1,
            "5" => 2,
            "75" => 3,
            _ => return None,
        };
        let whole: u32 = whole.parse().ok()?;
        whole.checked_mul(4)?.checked_add(quarters).map(Self)
    }

    pub const fn quarters(self) -> u32 {
        self.0
    }

    pub fn plus(self, other: Self) -> Self {
        Self(self.0.checked_add(other.0).expect(OVERFLOW))
    }
}

/// A pair of whole numbers, always in lowest terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Fraction {
    top: u128,
    bottom: u128,
}

impl Fraction {
    /// Panics if `bottom` is 0.
    pub fn new(top: u128, bottom: u128) -> Self {
        assert!(bottom > 0, "a fraction needs a bottom above 0");
        let (mut divisor, mut rest) = (bottom, top);
        while rest > 0 {
            (divisor, rest) = (rest, divisor % rest);
        }
        Self {
            top: top / divisor,
            bottom: bottom / divisor,
        }
    }

    pub fn percent(percent: u32) -> Self {
        Self::new(percent.into(), 100)
    }

    pub const fn top(self) -> u128 {
        self.top
    }

    pub const fn bottom(self) -> u128 {
        self.bottom
    }

    pub fn times(self, other: Self) -> Self {
        // Reduce crosswise first, so long chains of modifiers stay small.
        let left = Self::new(self.top, other.bottom);
        let right = Self::new(other.top, self.bottom);
        Self {
            top: left.top.checked_mul(right.top).expect(OVERFLOW),
            bottom: left.bottom.checked_mul(right.bottom).expect(OVERFLOW),
        }
    }
}

/// Ticks until the next activation, after keeping `saved` of `starting` AP.
///
/// `max(1, ceil(base cooldown × 100 / speed × (1 − max discount × saved / starting)))`,
/// rounded once. Pass 0 saved for a first activation.
pub fn delay(
    base_cooldown: u32,
    speed: u32,
    max_discount: Fraction,
    saved: u32,
    starting: u32,
) -> u32 {
    assert!(speed > 0, "speed must be above 0");
    assert!(
        starting > 0 && saved <= starting,
        "saved AP must fit the starting AP"
    );
    assert!(
        max_discount.top <= max_discount.bottom,
        "a discount cannot pass 1"
    );
    let mul = |a: u128, b: u128| a.checked_mul(b).expect(OVERFLOW);

    let whole = mul(max_discount.bottom, starting.into());
    let kept = whole - mul(max_discount.top, saved.into());
    let top = mul(mul(100, base_cooldown.into()), kept);
    let bottom = mul(speed.into(), whole);
    u32::try_from(top.div_ceil(bottom)).expect(OVERFLOW).max(1)
}

/// Rounds finished damage once, halves up. Any positive damage deals at least 1.
pub fn round_damage(damage: Fraction) -> u32 {
    if damage.top == 0 {
        return 0;
    }
    let double = |value: u128| value.checked_mul(2).expect(OVERFLOW);
    let top = double(damage.top)
        .checked_add(damage.bottom)
        .expect(OVERFLOW);
    u32::try_from(top / double(damage.bottom))
        .expect(OVERFLOW)
        .max(1)
}
