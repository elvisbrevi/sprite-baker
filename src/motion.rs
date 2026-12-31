//! Blender sends tracks of 2D landmarks in camera space. Split the interval that
//! is worst approximated by interpolating its endpoints. This captures reversals
//! (e.g. the apex of a jump) even when the start and end poses are identical.
use crate::{Bake, Sampling};
use anyhow::{Result, ensure};

pub fn candidates(job: &Bake, start: f64, end: f64) -> Result<Vec<f64>> {
    let lo = job.start.unwrap_or(start);
    let hi = job.end.unwrap_or(end);
    ensure!(
        lo.is_finite() && hi.is_finite() && hi >= lo,
        "Invalid frame range. The end frame must be at or after the start frame."
    );
    let intervals = (job.frames as usize - job.once as usize).max(1);
    let steps = match job.sampling {
        Sampling::Uniform => intervals,
        Sampling::Adaptive => {
            let factor = (48_usize.div_ceil(intervals)).max(6);
            intervals * factor
        }
    };
    Ok(evenly(lo, hi, steps))
}

pub fn evenly(lo: f64, hi: f64, steps: usize) -> Vec<f64> {
    (0..=steps)
        .map(|i| lo + (hi - lo) * i as f64 / steps as f64)
        .collect()
}

pub fn select(poses: &[Vec<f32>], count: usize, once: bool, mode: Sampling) -> Vec<usize> {
    if count == 1 {
        return vec![0];
    }
    let end = poses.len() - 1;
    let intervals = count - usize::from(once);
    let uniform = || (0..count).map(|i| i * end / intervals).collect();
    if mode == Sampling::Uniform {
        return uniform();
    }
    let dist = |a: &[f32], b: &[f32]| -> f64 {
        a.iter()
            .zip(b)
            .map(|(&x, &y)| ((x - y) as f64).powi(2))
            .sum()
    };
    let energy = poses.iter().map(|p| dist(p, &poses[0])).fold(0., f64::max);
    if energy < 1e-14 {
        return uniform();
    }

    // A small time penalty spreads samples over quieter parts of the clip.
    // Cache the cost per interval. Only the two new intervals need rescoring.
    let split = |left: usize, right: usize| {
        let score = |i: usize| {
            let t = (i - left) as f64 / (right - left) as f64;
            let error = poses[i]
                .iter()
                .zip(&poses[left])
                .zip(&poses[right])
                .map(|((&p, &a), &b)| (p as f64 - a as f64 * (1. - t) - b as f64 * t).powi(2))
                .sum::<f64>();
            let span = (right - left) as f64 / end as f64;
            let balance = 4. * t * (1. - t);
            (error / energy + 0.2 * span.powi(2) * balance) * balance.sqrt()
        };
        (left + 1..right)
            .map(|i| (score(i), left, i, right))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    };
    let mut chosen = vec![0, end];
    let mut segments = vec![];
    segments.extend(split(0, end));
    while chosen.len() <= intervals {
        let Some((index, _)) = segments
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.0.total_cmp(&b.1.0))
        else {
            return uniform();
        };
        let (_, left, i, right) = segments.swap_remove(index);
        chosen.push(i);
        segments.extend(split(left, i));
        segments.extend(split(i, right));
    }
    chosen.sort_unstable();
    chosen.truncate(count);
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_apex_and_avoids_repeating_loop_boundary() {
        let poses: Vec<_> = (0..=48)
            .map(|i| vec![if i == 13 { 10. } else { 0. }])
            .collect();
        assert_eq!(select(&poses, 3, true, Sampling::Adaptive), [0, 13, 48]);
        assert_eq!(select(&poses, 2, false, Sampling::Adaptive), [0, 13]);
        assert_eq!(select(&poses, 4, false, Sampling::Uniform), [0, 12, 24, 36]);
    }

    #[test]
    fn stable_count_and_order() {
        for k in [1, 2, 5, 8, 31, 128] {
            let poses: Vec<_> = (0..=6 * k).map(|i| vec![(i as f32).sin()]).collect();
            for once in [true, false] {
                let selected = select(&poses, k, once, Sampling::Adaptive);
                assert_eq!(selected.len(), k);
                assert!(selected.windows(2).all(|w| w[1] > w[0]));
                assert_eq!(selected[k - 1] == 6 * k, once && k > 1);
            }
        }
        assert_eq!(
            select(&vec![vec![1.]; 49], 3, false, Sampling::Adaptive),
            [0, 16, 32]
        );
    }
}
