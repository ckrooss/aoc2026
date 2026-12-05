/// Test each solution length k
/// For input at i, the character at (i%k) must be equal.
/// After checking and collecting the required characters, fill the rest with 'r'
fn shortest_sequence(seq: &str) -> Option<String> {
    let n = seq.len();
    
    
    for k in 1..=n {
        let mut colors: Vec<Option<char>> = vec![None; k];
        let mut ok = true;
        //println!("\nk={k}");

        for (i, c) in seq.chars().enumerate() {
            let r = i % k;
            //println!("i={i}, r={r}");
            
            if c == '?' {
                //println!("Skipping '?'");
                continue;
            }

            if let Some(color) = colors[r] {
                if color != c {
                    //println!("k={k} invalid, {} != {c}", colors[r]);
                    ok = false;
                    break;
                }
            }
            else {
                //println!("ok, insert {c}");
                colors[r] = Some(c);
            }
        }
        if ok {
            //println!("k={} valid", k);
            return Some(colors.iter().map(|c|c.unwrap_or('r')).collect());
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