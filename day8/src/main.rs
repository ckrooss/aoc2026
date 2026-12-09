struct Sequence {
    curr: String,
    n: usize
}

impl Sequence {
    fn new(seed: &str) -> Self {
        Self { curr: seed.to_owned(), n: 1 }
    }
}

impl Iterator for Sequence {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        for idx in (self.n-1..self.n-1+self.n).rev() {
            self.curr.push(self.curr.chars().nth(idx).unwrap());
        }
        self.n += 1;
        Some(self.curr.clone())
    }
}

struct Params {
    seed: String,
    start: usize,
    len: usize
}

fn get_password(params: Params) -> String {
    let mut seq = Sequence::new(&params.seed);
    while seq.curr.len() < params.start + params.len {
        seq.next();
    }

    seq.curr.chars().skip(params.start - 1).take(params.len).collect()
}

fn char_at(seed: &[u8], mut idx: u64) -> char {
    let l0 = seed.len() as u64;
    while idx >= l0 {
        let d = idx - l0;
        let mut n = ((1.0 + (1.0 + 8.0 * d as f64).sqrt()) / 2.0).floor() as u64;

        // Guard against any floating-point rounding
        while (n - 1) * n / 2 > d {
            n -= 1;
        }
        while n * (n + 1) / 2 <= d {
            n += 1;
        }

        let offset = d - (n - 1) * n / 2;
        idx = (2 * n - 2) - offset;
    }
    seed[idx as usize] as char
}

fn get_password_fast(seed: &str, start: u64, len: u64) -> String {
    let bytes = seed.as_bytes();
    ((start - 1)..(start - 1 + len))
        .map(|i| char_at(bytes, i))
        .collect()
}

fn task1() {
    let params = Params{seed: "vfdshmpk".to_owned(), start: 1666, len: 16};
    let password = get_password(params);
    println!("Password: {}", password);
}

fn task2() {
    let password = get_password_fast("vfdshmpk", 1666 + 100000000000000, 16);
    println!("Password: {}", password);
}


fn main() {
    task1();
    task2();
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_iterator() {
        let mut s = Sequence::new("abcde");

        assert_eq!(s.next().unwrap(), "abcdea");
        assert_eq!(s.next().unwrap(), "abcdeacb");
        assert_eq!(s.next().unwrap(), "abcdeacbedc");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaed");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcae");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcaecdebca");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcaecdebcaaccdebc");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd");
        assert_eq!(s.next().unwrap(), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc");
    }

    #[test]
    fn get_password_test() {
        let params = Params{seed: "abcde".to_owned(), start: 60, len: 8};
        assert_eq!(get_password(params), "dceacbed");
    }

    #[test]
    fn find_pattern() {
        let mut s = Sequence::new("123456789");
        for _ in 0..100 {
            s.next();
        }
        println!("{}", s.curr);
        assert!(false);
    }
}