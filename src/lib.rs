/// There are three fields that affect the range:
/// start : the starting value of the range
/// stop :  the stoping value of the range
/// step :  the distance from one element in the range to the next
///
/// Please note that the step is unidirectional.
/// we can only move inside the range implicitly
/// set by the start and stop range:
/// If start < stop, then the range is [start,stop).
/// If stop < start, then the range is (stop,start].
///
#[derive(Debug)]
pub struct IntRange {
    start: i32,
    stop: i32,
    step: usize,
}

impl IntRange {
    pub fn new(start: i32, stop: i32, step: usize) -> IntRange {
        // The step size has to be positive
        if step < 1 {
            panic!("Range: step has to be a positive whole number.");
        }

        IntRange { start, stop, step }
    }

    /// Returns the length of the arrange.
    #[inline]
    pub fn len(&self) -> usize {
        if self.start == self.stop {
            0
        } else if self.start < self.stop {
            // Half-open range [start, stop)
            ((self.stop as i64 - self.start as i64 - 1) as usize) / self.step
                + 1
        } else {
            // Inclusive range (stop..=start).rev()
            ((self.start as i64 - self.stop as i64) as usize) / self.step + 1
        }
    }

    /// Creates a range of Vec<i32> type.
    ///
    ///
    pub fn range(&self) -> Vec<i32> {
        // Checking range inputs to verify that they can be used to generate a range
        if self.step == 0 {
            panic!("Range: step cannot be zero");
        }
        // The start and stop value need to differ
        if self.start == self.stop {
            panic!("Range: start and stop cannot be the same");
        }

        let mut vector: Vec<i32> = Vec::with_capacity(self.len());

        if self.start > self.stop {
            // Handles decreasing ranges, for example: start=1 to stop=-10, by step=1
            for v in (self.stop..=self.start).rev().step_by(self.step) {
                vector.push(v);
            }
        } else {
            // Handles increasing ranges, for example: start=1 to stop=10, by step=1
            for v in (self.start..self.stop).step_by(self.step) {
                vector.push(v);
            }
        }

        vector
    }
}

#[derive(Debug)]
pub struct FloatRange {
    start: f64,
    stop: f64,
    step: f64,
}

impl FloatRange {
    pub fn new(start: f64, stop: f64, step: f64) -> FloatRange {
        // The step size has to be positive
        if step <= 0f64 {
            panic!("Range: step has to be a positive number.");
        }

        FloatRange { start, stop, step }
    }

    /// Returns the length of the arrange.
    ///
    /// TODO: handle steps that are diff than 1
    #[inline]
    pub fn len(&self) -> usize {
        // (2.0-1.0)/0.2=5
        ((self.stop - self.start) / self.step).abs() as usize
    }

    /// Creates a range of Vec<i32> type.
    ///
    ///
    pub fn range(&self) -> Vec<f64> {
        // Checking range inputs to verify that they can be used to generate a range
        if self.step <= 0f64 {
            panic!("Range: step has to be a positive number");
        }
        if self.start == self.stop {
            panic!("Range: start and stop cannot be the same");
        }

        // vector is used to hold the range of values we generate based on the
        // start, stop, step values passed.
        let mut vector: Vec<f64> = Vec::with_capacity(self.len());

        // Two different loops are used to handle two different key situations
        // 1. The start value is lower than the stop value.
        // 2. The start value is higher than the stop value.
        // (1) is supposed to be the more common pattern.
        if self.start < self.stop {
            // Decreasing ranges, e.g.: start=1 to stop=-10, by step=1
            let mut v: f64 = self.start;
            while v < self.stop {
                vector.push(v);
                v = v + self.step;
            }
        } else if self.start > self.stop {
            // Increasing ranges, e.g.: start=1 to stop=10, by step=1
            let mut v: f64 = self.start;
            while v > self.stop {
                vector.push(v);
                v = v - self.step;
            }
        }

        vector
    }
}

#[cfg(test)]
mod tests {
    use super::IntRange;

    #[test]
    fn len_matches_range_ascending() {
        for &step in &[1, 2, 3, 5, 10, 100] {
            let r = IntRange::new(1, 10, step);
            assert_eq!(
                r.len(),
                r.range().len(),
                "start=1, stop=10, step={}",
                step
            );
        }
        for &step in &[1, 2, 3, 5, 10, 11] {
            let r = IntRange::new(0, 10, step);
            assert_eq!(
                r.len(),
                r.range().len(),
                "start=0, stop=10, step={}",
                step
            );
        }
    }

    #[test]
    fn len_matches_range_descending() {
        for &step in &[1, 2, 3, 5, 9, 10, 100] {
            let r = IntRange::new(10, 1, step);
            assert_eq!(
                r.len(),
                r.range().len(),
                "start=10, stop=1, step={}",
                step
            );
        }
        for &step in &[1, 2, 3] {
            let r = IntRange::new(1, 0, step);
            assert_eq!(
                r.len(),
                r.range().len(),
                "start=1, stop=0, step={}",
                step
            );
        }
    }

    #[test]
    fn len_matches_range_negative_bounds() {
        for &(start, stop) in &[(-10, 10), (5, -5), (-10, -2), (-2, -10)] {
            for &step in &[1, 2, 3, 5, 25] {
                let r = IntRange::new(start, stop, step);
                assert_eq!(
                    r.len(),
                    r.range().len(),
                    "start={}, stop={}, step={}",
                    start,
                    stop,
                    step
                );
            }
        }
    }

    #[test]
    fn len_zero_when_start_equals_stop() {
        assert_eq!(IntRange::new(0, 0, 1).len(), 0);
        assert_eq!(IntRange::new(5, 5, 3).len(), 0);
        assert_eq!(IntRange::new(-5, -5, 2).len(), 0);
    }

    #[test]
    fn len_large_bounds_no_overflow() {
        let span = (i32::MAX as i64 - i32::MIN as i64) as usize;
        assert_eq!(IntRange::new(i32::MIN, i32::MAX, 1).len(), span);
        assert_eq!(
            IntRange::new(i32::MIN, i32::MAX, 2).len(),
            (span - 1) / 2 + 1
        );
        assert_eq!(IntRange::new(i32::MIN, i32::MAX, usize::MAX).len(), 1);
        assert_eq!(IntRange::new(i32::MAX, i32::MIN, 2).len(), span / 2 + 1);
        assert_eq!(IntRange::new(i32::MAX, i32::MIN, usize::MAX).len(), 1);
        #[cfg(target_pointer_width = "64")]
        assert_eq!(IntRange::new(i32::MAX, i32::MIN, 1).len(), span + 1);
    }
}
