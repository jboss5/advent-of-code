fn main() {
    let input = aoc_utils::get_lines_str("input.txt")
        .map(|l| l.unwrap() + "\n")
        .collect::<String>();

    println!("p1: {}", p1(input.as_str()));
}

fn p1(input: &str) -> String {
    let mut tokens = input.split("\n");
    let seed = tokens.next().unwrap().split(":").map(|s| s.trim()).collect::<Vec<&str>>()[1];
    let start = tokens.next().unwrap().split(":").map(|s| s.trim()).collect::<Vec<&str>>()[1].parse::<usize>().unwrap();
    let len = tokens.next().unwrap().split(":").map(|s| s.trim()).collect::<Vec<&str>>()[1].parse::<usize>().unwrap();
    let mut count = 0_usize;
    let mut password = seed.chars().collect::<Vec<char>>();
    while password.len() < start+len+1 {
        if count == 0 {
            password.push(password[count]);
        } else {
            for i in (count..count+count+1).rev() {
                password.push(password[i]);
            }
        }

        count += 1;
    }

    let mut out = String::new();
    for i in start-1..start+len-1 {
        out.push(password[i]);
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        assert_eq!(p1(input), "dceacbed");
    }
}