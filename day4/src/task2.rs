/// Test each solution length k
/// For input at i, the character at (i%k) must be equal.
/// After checking and collecting the required characters, fill the rest with 'r'
fn shortest_sequence(seq: &str) -> Option<String> {
    let n = seq.len();
    
    
    for k in 1..=n {
        let mut colors: Vec<char> = vec!['?'; n];
        let mut seen: Vec<bool> = vec![false; n];
        let mut ok = true;
        println!("\nk={k}");

        for (i, c) in seq.chars().enumerate() {
            let r = i % k;
            println!("i={i}, r={r}");
            
            if c == '?' {
                println!("Skipping '?'");
                continue;
            }

            if seen[r] {
                if colors[r] != c {
                    println!("k={k} invalid, {} != {c}", colors[r]);
                    ok = false;
                    break;
                }
                else {
                    println!("ok, checked {c}");
                }
            }
            else {
                println!("ok, insert {c}");
                colors[r] = c;
                seen[r] = true;
            }
        }
        if ok {
            println!("k={} valid", k);
            let mut result = String::new();
            for color in colors.iter().take(k) {
                if *color != '?' {
                    result.push(*color);
                }
                else {
                    result.push('r');
                }
            }
            println!("result={}", result);
            return Some(result);
        }
    }

    None
}

fn main() {
    let input = include_str!("../input.txt");
    let pattern = shortest_sequence(&input.replace("\n", "")).unwrap();
    println!("{}", pattern);
    println!("Total len: {}",pattern.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_sequence_examples() {
        assert_eq!(shortest_sequence("rgbrgbrgbr").unwrap(), "rgb");
        assert_eq!(shortest_sequence("?rv").unwrap(), "vr");
        assert_eq!(shortest_sequence("r?rg?").unwrap(), "rg");
    }

    #[test]
    fn matches_long() {
        assert_eq!(shortest_sequence("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r").unwrap(), "rrovbrgogryyrvro");
    }
}