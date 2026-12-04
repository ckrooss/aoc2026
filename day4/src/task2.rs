const COLORS:[char; 6] = ['r','o','y','g','b','v'];

/// Repeat the characters in seq to fill the string until size len
fn printer(seq: &str, len: usize) -> String {
    seq.chars().cycle().take(len).collect()
}

/// Return true if a single character pattern matches the sequence
fn single_char(seq: &str) -> Option<char> {
    use std::collections::HashSet;

    let chars:HashSet<char> = std::collections::HashSet::from_iter(seq.chars());
    if chars.len() == 1 {
        let c = seq.chars().next();

        match c {
            Some('?') => Some('r'),
            Some(other) => Some(other),
            None => None
        }
    }
    else {
        None
    }
    

}

/// Return true if the repeated pattern matches seq, taking wildcards into account
fn matches(seq: &str, pattern: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }
    
    let mut it = pattern.chars().cycle();

    for a in seq.chars() {
        let b = it.next().unwrap();

        if a != b && a != '?' {
            return false;
        }
    }
    true
}



fn shortest_sequence(seq: &str, index: Option<usize>, pattern: Option<String>) -> Option<String> {
    let mut pattern = pattern.unwrap_or_default();
    //println!("Pattern: {pattern}");

    if let Some(c) = single_char(seq) {
        return Some(c.to_string());
    }

    if matches(seq, &pattern) {
        return Some(pattern);
    }

    for (index, c) in seq.chars().enumerate().skip(index.unwrap_or(0)) {
        if c == '?' {
            let results = COLORS.iter().map(|&color| {
                let mut with_color: String = pattern.clone();
                with_color.push(color);
                shortest_sequence(seq, Some(index+1), Some(with_color))
            });
    
            let best = results.into_iter().flatten().min_by(|a,b| a.len().cmp(&b.len()));
            let result_without_any = shortest_sequence(seq, Some(index+1), Some(pattern.clone()));

            return match (best, result_without_any) {
                (Some(r1), Some(r2)) => {
                    if r1.len() <= r2.len() {
                        Some(r1)
                    }
                    else {
                        Some(r2)
                    }
                },
                (Some(r1), None) => Some(r1),
                (None, Some(r2)) => Some(r2),
                (None, None) => None,
            }
        }
        else {
            pattern.push(c);
        }

        if matches(seq, &pattern) {
            return Some(pattern);
        }
    }

    //println!("could not find a matching pattern");
    None
}

fn main() {
    let input = include_str!("../input.txt");
    let pattern = shortest_sequence(&input.replace("\n", ""), None, None).unwrap();
    println!("{}", pattern);
    println!("Total len: {}",pattern.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solution_matches(seq: &str, len: usize) -> bool {
        let res = shortest_sequence(seq, None, None).unwrap();
        matches(seq, &res) && res.len() == len
    }

    #[test]
    fn shortest_sequence_examples() {
        assert_eq!(shortest_sequence("rgbrgbrgbr", None, None).unwrap(), "rgb");
        assert_eq!(shortest_sequence("?rv", None, None).unwrap(), "vr");
        assert!(solution_matches("o??v???y", "ovyvo".len()));
        assert!(solution_matches("??bg?v??", "bvbg".len()));
        assert!(solution_matches("??b?????", "b".len()));
        assert!(solution_matches("???", "r".len()));

        assert_eq!(shortest_sequence("r?rg?", None, None).unwrap(), "rg");
    }

    #[test]
    fn printer_output() {
        assert_eq!(printer("r", 3), "rrr");
        assert_eq!(printer("rg", 3), "rgr");
        assert_eq!(printer("rgb", 4), "rgbr");
        assert_eq!(printer("rgb", 5), "rgbrg");
        assert_eq!(printer("rgbrgb", 2), "rg");

        assert_eq!(printer("b", 3), "bbb");
        assert_eq!(printer("bg", 3), "bgb");
        assert_eq!(printer("bgb", 4), "bgbb");
        assert_eq!(printer("bgbg", 5), "bgbgb");
        assert_eq!(printer("bgbg", 2), "bg");
    }

    #[test]
    fn matches_patterns() {
        assert!(matches("?", "abc"));
        assert!(matches("a?", "ac"));
        assert!(matches("a?a", "a"));
        assert!(matches("a?", "a"));

        assert!(matches("a?b", "aab"));
        assert!(matches("a?b", "abb"));
        assert!(matches("abc", "abc"));
        assert!(matches("???", "ccc"));

        assert!(!matches("a?b", "bbb"));
        assert!(!matches("a?b", "aba"));
        assert!(!matches("abc", "aba"));
        assert!(!matches("?rv", "rv"));
    }

    #[test]
    fn matches_examples() {
        assert!(matches("rgbrgbrgbr", "rgb"));
        assert!(matches("?rv", "vr"));
        assert!(matches("o??v???y", "ovyvo"));
        assert!(matches("??bg?v??", "bvbg"));
        assert!(matches("??b?????", "b"));
        assert!(matches("???", "r"));
    }
    #[test]
    fn matches_long() {
    assert!(solution_matches("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", "rrovbrgogryybvro".len()));
    }
}