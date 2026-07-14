use std::env;

fn is_magic(board: &[u8; 9]) -> bool {
    let sums = [
        board[0] as u32 + board[1] as u32 + board[2] as u32,
        board[3] as u32 + board[4] as u32 + board[5] as u32,
        board[6] as u32 + board[7] as u32 + board[8] as u32,
        board[0] as u32 + board[3] as u32 + board[6] as u32,
        board[1] as u32 + board[4] as u32 + board[7] as u32,
        board[2] as u32 + board[5] as u32 + board[8] as u32,
        board[0] as u32 + board[4] as u32 + board[8] as u32,
        board[2] as u32 + board[4] as u32 + board[6] as u32,
    ];
    sums.iter().all(|&s| s == 15)
}

fn solve(puzzle: [u8; 9]) -> Vec<[u8; 9]> {
    // Validate input and mark used numbers
    let mut used = [false; 10]; // index 1..9
    for &v in puzzle.iter() {
        if v > 9 {
            return vec![];
        }
        if v >= 1 && v <= 9 {
            if used[v as usize] {
                return vec![]; // duplicate in input -> no solutions
            }
            used[v as usize] = true;
        }
    }

    let mut cur = puzzle;
    let mut solutions = Vec::new();

    fn backtrack(pos: usize, cur: &mut [u8; 9], used: &mut [bool; 10], sols: &mut Vec<[u8; 9]>) {
        if pos == 9 {
            if is_magic(cur) {
                sols.push(*cur);
            }
            return;
        }

        if cur[pos] != 0 {
            backtrack(pos + 1, cur, used, sols);
            return;
        }

        for n in 1u8..=9u8 {
            if used[n as usize] {
                continue;
            }
            // place n
            cur[pos] = n;
            used[n as usize] = true;

            // Quick prune: if any completed row/col/diag doesn't sum to 15, skip
            let prune = {
                let check = |a: usize, b: usize, c: usize| {
                    if cur[a] != 0 && cur[b] != 0 && cur[c] != 0 {
                        (cur[a] + cur[b] + cur[c]) != 15
                    } else {
                        false
                    }
                };
                check(0, 1, 2)
                    || check(3, 4, 5)
                    || check(6, 7, 8)
                    || check(0, 3, 6)
                    || check(1, 4, 7)
                    || check(2, 5, 8)
                    || check(0, 4, 8)
                    || check(2, 4, 6)
            };

            if !prune {
                backtrack(pos + 1, cur, used, sols);
            }

            // undo
            cur[pos] = 0;
            used[n as usize] = false;
        }
    }

    backtrack(0, &mut cur, &mut used, &mut solutions);
    solutions
}

fn parse_arg_to_board(s: &str) -> Option<[u8; 9]> {
    // Accept formats:
    // - nine chars like ".23.7...." where '.' or '0' means empty
    // - nine numbers separated by spaces (0 for empty)
    let s = s.trim();
    if s.contains(' ') {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 9 {
            return None;
        }
        let mut board = [0u8; 9];
        for (i, p) in parts.iter().enumerate() {
            if p == &"." || p == &"_" {
                board[i] = 0;
                continue;
            }
            match p.parse::<u8>() {
                Ok(0) => board[i] = 0,
                Ok(v @ 1..=9) => board[i] = v,
                _ => return None,
            }
        }
        return Some(board);
    }

    // no spaces — accept a 9-char string
    if s.len() == 9 {
        let mut board = [0u8; 9];
        for (i, ch) in s.chars().enumerate() {
            match ch {
                '.' | '0' | '_' => board[i] = 0,
                '1'..='9' => board[i] = (ch as u8 - b'0') as u8,
                _ => return None,
            }
        }
        return Some(board);
    }

    None
}

fn print_board(board: &[u8; 9]) {
    for r in 0..3 {
        println!("{} {} {}", board[r * 3], board[r * 3 + 1], board[r * 3 + 2]);
    }
}

fn usage() {
    eprintln!("Usage:");
    eprintln!("  cargo run -- [puzzle]");
    eprintln!("Where [puzzle] can be:");
    eprintln!("  - nine chars like .23.7.... ('.' or '0' or '_' = empty)");
    eprintln!("  - nine numbers separated by spaces, e.g. '0 2 3 4 0 6 7 8 0'");
    eprintln!("If no puzzle is provided the program prints all valid 3x3 magic squares.");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let board = if args.is_empty() {
        [0u8; 9]
    } else if args.len() == 1 {
        match parse_arg_to_board(&args[0]) {
            Some(b) => b,
            None => {
                usage();
                return;
            }
        }
    } else {
        // multiple args — try to parse as nine separate tokens
        let joined = args.join(" ");
        match parse_arg_to_board(&joined) {
            Some(b) => b,
            None => {
                usage();
                return;
            }
        }
    };

    let sols = solve(board);
    if sols.is_empty() {
        println!("No solutions found.");
        return;
    }

    println!("Found {} solution(s):", sols.len());
    for (i, s) in sols.iter().enumerate() {
        println!("-- Solution {} --", i + 1);
        print_board(s);
    }
}
