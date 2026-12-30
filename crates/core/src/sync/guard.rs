use std::collections::BTreeMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

const MOST_FAILURES: usize = 5;
const WINDOW: Duration = Duration::from_secs(60);
const IGNORED: Duration = Duration::from_secs(600);
const MOST_ADDRESSES: usize = 256;

#[derive(Debug, Default)]
pub struct Guard {
    failures: BTreeMap<IpAddr, Vec<Instant>>,
    ignored: BTreeMap<IpAddr, Instant>,
}

impl Guard {
    pub fn lets_in(&mut self, a: IpAddr, now: Instant) -> bool {
        if let Some(t) = self.ignored.get(&a) {
            if now < *t + IGNORED {
                return false;
            }
            self.ignored.remove(&a);
        }
        true
    }

    pub fn failed(&mut self, a: IpAddr, now: Instant) {
        if self.failures.len() >= MOST_ADDRESSES {
            self.failures.pop_first();
        }
        let mut l = Vec::new();
        for t in self.failures.remove(&a).unwrap_or_default() {
            if now < t + WINDOW {
                l.push(t);
            }
        }
        l.push(now);
        if l.len() >= MOST_FAILURES {
            if self.ignored.len() >= MOST_ADDRESSES {
                self.ignored.pop_first();
            }
            self.ignored.insert(a, now);
        } else {
            self.failures.insert(a, l);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_failures_in_a_minute_are_ignored_for_ten() {
        let a: IpAddr = [10, 0, 0, 9].into();
        let b: IpAddr = [10, 0, 0, 8].into();
        let t = Instant::now();
        let mut g = Guard::default();
        for k in 0..5 {
            assert!(g.lets_in(a, t));
            g.failed(a, t + Duration::from_secs(k));
        }
        assert!(!g.lets_in(a, t + Duration::from_secs(10)));
        assert!(g.lets_in(b, t + Duration::from_secs(10)));
        assert!(g.lets_in(a, t + Duration::from_secs(610)));
    }

    #[test]
    fn slow_failures_are_forgiven() {
        let a: IpAddr = [10, 0, 0, 9].into();
        let t = Instant::now();
        let mut g = Guard::default();
        for k in 0..20 {
            g.failed(a, t + Duration::from_secs(k * 30));
        }
        assert!(g.lets_in(a, t + Duration::from_secs(600)));
    }
}
