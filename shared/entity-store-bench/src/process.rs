use std::time::{Duration, Instant};

use crate::mix::{Digest, Key, MASK, OUTCOME_MARK, OUTCOME_MASK, chosen, mix3};
use crate::pack::{Step, Via};
use crate::table::Table;
use crate::{Reads, Store};

pub const ATTENDED_SALT: u64 = 0xA77E;

#[inline]
#[must_use]
pub fn sum_reads(tick: i64, reads: &Reads<'_>) -> i64 {
    let mut sum = tick;
    for read in reads {
        for word in *read {
            sum += *word;
        }
    }
    sum
}

#[inline]
pub fn blend(write: &mut [i64], sum: i64, mul: i64, add: i64) {
    for (place, word) in (1..).zip(write) {
        *word = (word.wrapping_mul(mul) + sum + add + place) & MASK;
    }
}

#[inline]
#[must_use]
pub const fn is_outcome(first: i64) -> bool {
    first & OUTCOME_MASK == OUTCOME_MARK
}

pub fn hand_back(outcomes: &mut Digest, count: &mut u64, step: usize, found: &mut Vec<(Key, i64)>) {
    found.sort_unstable();
    for (key, value) in found.drain(..) {
        outcomes.push(step as u64);
        outcomes.push(key);
        outcomes.push_signed(value);
        *count += 1;
    }
}

pub fn run_native<S: Store>(table: &mut Table<S>, at: usize, clock: &mut Duration) -> u64 {
    let Step { via, write, mul, add, .. } = table.plan.steps[at];
    let read = table.plan.steps[at].read.clone();
    let tick = table.tick.cast_signed();
    let mut found = std::mem::take(&mut table.found);
    let mut rows = 0u64;
    match via {
        Via::Each => {
            let start = Instant::now();
            table.store.each(write, &read, |key, words, reads| {
                rows += 1;
                blend(words, sum_reads(tick, reads), mul, add);
                if is_outcome(words[0]) {
                    found.push((key, words[0]));
                }
            });
            *clock += start.elapsed();
        }
        Via::Site => {
            let rate = table.plan.pack.rates.attended_sites;
            let seed = table.plan.pack.seed;
            let attended: Vec<u32> = table
                .followed
                .iter()
                .copied()
                .filter(|site| chosen(mix3(seed ^ ATTENDED_SALT, table.tick, u64::from(*site)), rate))
                .collect();
            let start = Instant::now();
            for site in attended {
                table.store.each_in_site(site, write, &read, |key, words, reads| {
                    rows += 1;
                    blend(words, sum_reads(tick, reads), mul, add);
                    if is_outcome(words[0]) {
                        found.push((key, words[0]));
                    }
                });
            }
            *clock += start.elapsed();
        }
        Via::Carried => {
            let start = Instant::now();
            table.store.each_carried(write, read[0], |key, words, carrier| {
                rows += 1;
                blend(words, sum_reads(tick, &[carrier, &[], &[]]), mul, add);
                if is_outcome(words[0]) {
                    found.push((key, words[0]));
                }
            });
            *clock += start.elapsed();
        }
        Via::Members => {
            let mut sums = vec![0i64; table.groups.len()];
            let start = Instant::now();
            table.store.each_member(write, |group, _, words| {
                rows += 1;
                sums[group as usize] += words[0];
            });
            *clock += start.elapsed();
            found.extend(sums.iter().enumerate().map(|(group, sum)| (group as Key, sum & MASK)));
        }
    }
    hand_back(&mut table.outcomes, &mut table.outcome_count, at, &mut found);
    table.found = found;
    rows
}
