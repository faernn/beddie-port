//! Shares of a budget that is set anew again and again.
//!
//! A share is always taken of the budgets as they were at the start. Taken of
//! what the last change left, every change would make them smaller, a raise
//! too.

/// `native` budgets out of a pool of `own` bytes, brought to a pool of `to`.
/// Budgets up to `floor` stay, larger ones never go below it, and all are
/// whole `grain`s. With `to` at or above `own` they are the native ones; for a
/// pool made larger see [`larger`].
pub fn shares<const N: usize>(native: &[u64; N], own: u64, to: u64, floor: u64, grain: u64) -> [u64; N] {
    if own == 0 || to == 0 || to >= own {
        return *native;
    }
    let small: u64 = native.iter().filter(|&&n| n <= floor).sum();
    let left = u128::from(to.saturating_sub(small));
    let of = u128::from(own.saturating_sub(small).max(1));
    native.map(|n| {
        if n <= floor {
            return n;
        }
        let share = (u128::from(n) * left / of) as u64;
        (share - share % grain.max(1)).max(floor)
    })
}

/// The same for a pool that grew from `own` to `to` bytes: each budget above
/// `floor` by the same part. At or under `own`, the native ones.
pub fn larger<const N: usize>(native: &[u64; N], own: u64, to: u64, floor: u64, grain: u64) -> [u64; N] {
    if own == 0 || to <= own {
        return *native;
    }
    native.map(|n| {
        let share = (u128::from(n) * u128::from(to) / u128::from(own)) as u64;
        if n <= floor { n } else { share - share % grain.max(1) }
    })
}

#[cfg(test)]
mod tests {
    use super::{larger, shares};

    #[test]
    fn a_larger_pool_makes_all_but_the_small_ones_larger() {
        let of = |to: u64| larger(&NATIVE, 3000 * M, to * M, 16 * M, 64 << 10);
        assert_eq!(of(4500), [8 * M, 600 * M, 1350 * M, 1800 * M]);
        assert_eq!([of(3000), of(100)], [NATIVE; 2]);
    }

    const M: u64 = 1 << 20;
    const NATIVE: [u64; 4] = [8 * M, 400 * M, 900 * M, 1200 * M];

    fn at(to: u64) -> [u64; 4] {
        shares(&NATIVE, 3000 * M, to * M, 16 * M, 64 << 10)
    }

    #[test]
    fn down_and_up_again_ends_where_it_began() {
        assert!(at(2000)[2] < at(2500)[2]);
        assert_eq!(at(3000), NATIVE);
        assert_eq!(at(4000), NATIVE);
        assert_eq!(at(0), NATIVE);
    }

    #[test]
    fn small_ones_stay_and_the_sum_fits() {
        let s = at(1500);
        assert_eq!(s[0], 8 * M);
        assert!(s.iter().sum::<u64>() <= 1500 * M);
        assert!(at(20).iter().skip(1).all(|&b| b == 16 * M));
        assert!(s.iter().all(|b| b % (64 << 10) == 0));
    }
}
