use std::io::{self, BufRead, Write};

const SIDE: usize = 4;
const GOAL: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dir { Up, Down, Left, Right }

impl Dir {
    const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];
    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down, Self::Down => Self::Up,
            Self::Left => Self::Right, Self::Right => Self::Left,
        }
    }
    fn parse(s: &str) -> Option<Self> {
        match s {
            "u" => Some(Self::Up), "d" => Some(Self::Down),
            "l" => Some(Self::Left), "r" => Some(Self::Right), _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Board { tiles: [u8; 16], blank: usize }

impl Board {
    fn goal() -> Self { Self { tiles: GOAL, blank: 15 } }
    fn solved(&self) -> bool { self.tiles == GOAL }
    fn target(&self, dir: Dir) -> Option<usize> {
        match dir {
            Dir::Up if self.blank >= SIDE => Some(self.blank - SIDE),
            Dir::Down if self.blank < 12 => Some(self.blank + SIDE),
            Dir::Left if self.blank % SIDE > 0 => Some(self.blank - 1),
            Dir::Right if self.blank % SIDE < SIDE - 1 => Some(self.blank + 1),
            _ => None,
        }
    }
    fn slide(&mut self, dir: Dir) -> bool {
        let Some(next) = self.target(dir) else { return false; };
        self.tiles.swap(self.blank, next);
        self.blank = next;
        true
    }
    fn distance(&self) -> usize {
        self.tiles.iter().enumerate().filter(|(_, t)| **t != 0)
            .map(|(i, t)| {
                let goal = *t as usize - 1;
                (i / SIDE).abs_diff(goal / SIDE) + (i % SIDE).abs_diff(goal % SIDE)
            }).sum()
    }
    fn render(&self, mut out: impl Write) -> io::Result<()> {
        writeln!(out, "+----+----+----+----+")?;
        for row in self.tiles.chunks(SIDE) {
            for tile in row {
                if *tile == 0 { write!(out, "|    ")?; }
                else { write!(out, "| {:>2} ", tile)?; }
            }
            writeln!(out, "|\n+----+----+----+----+")?;
        }
        Ok(())
    }
}

fn next_random(state: &mut u64) -> u64 {
    // SplitMix64: deterministic scrambling, not a cryptographic RNG.
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn scramble(seed: u64, steps: usize) -> (Board, Vec<Dir>) {
    let mut board = Board::goal();
    let mut state = seed;
    let mut path = Vec::new();
    for _ in 0..steps {
        let choices: Vec<_> = Dir::ALL.iter().copied().filter(|d| {
            board.target(*d).is_some() && path.last().map_or(true, |p: &Dir| p.opposite() != *d)
        }).collect();
        let dir = choices[(next_random(&mut state) % choices.len() as u64) as usize];
        assert!(board.slide(dir));
        path.push(dir);
    }
    // A long legal random walk may revisit the goal. Ensure a playable board.
    if board.solved() {
        let dir = Dir::ALL.iter().copied().find(|d| board.target(*d).is_some()
            && path.last().map_or(true, |p| p.opposite() != *d)).unwrap();
        assert!(board.slide(dir));
        path.push(dir);
    }
    (board, path)
}

fn play(mut board: Board, input: impl BufRead, mut out: impl Write) -> io::Result<()> {
    let mut history: Vec<Dir> = Vec::new();
    writeln!(out, "Move the empty space: u/d/l/r | z undo | q quit")?;
    board.render(&mut out)?;
    for line in input.lines() {
        let line = line?;
        match line.trim() {
            "q" => return Ok(()),
            "z" => {
                if let Some(dir) = history.pop() {
                    assert!(board.slide(dir.opposite()));
                } else { writeln!(out, "Nothing to undo.")?; }
            }
            command => match Dir::parse(command) {
                Some(dir) if board.slide(dir) => history.push(dir),
                Some(_) => { writeln!(out, "That move hits an edge.")?; }
                None => { writeln!(out, "Use u/d/l/r, z, or q.")?; }
            },
        }
        board.render(&mut out)?;
        writeln!(out, "Moves: {} | Tile distance: {}", history.len(), board.distance())?;
        if board.solved() { writeln!(out, "Solved!")?; return Ok(()); }
        out.flush()?;
    }
    Ok(())
}

fn run(args: &[String], input: impl BufRead, mut out: impl Write) -> Result<(), String> {
    let usage = "Usage: tile-drift [seed (u64)] [walk length: 1..=1000] | --demo";
    if args == ["--demo"] {
        let (mut board, path) = scramble(27, 24);
        writeln!(out, "Seed 27 | Scramble: {} legal moves | Tile distance: {}", path.len(), board.distance()).map_err(|e| e.to_string())?;
        board.render(&mut out).map_err(|e| e.to_string())?;
        for dir in path.iter().rev() { assert!(board.slide(dir.opposite())); }
        assert!(board.solved());
        writeln!(out, "Replay restored all 15 tiles.").map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.len() > 2 { return Err(usage.into()); }
    let seed = args.first().map_or(Ok(27), |s| s.parse::<u64>()).map_err(|_| usage.to_string())?;
    let steps = args.get(1).map_or(Ok(24), |s| s.parse::<usize>()).map_err(|_| usage.to_string())?;
    if !(1..=1000).contains(&steps) { return Err(usage.into()); }
    let (board, path) = scramble(seed, steps);
    writeln!(out, "Seed {seed} | Scramble: {} legal moves", path.len()).map_err(|e| e.to_string())?;
    play(board, input, out).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args, io::stdin().lock(), io::stdout().lock()) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn no_row_wrap() {
        let mut b = Board::goal();
        assert!(!b.slide(Dir::Right)); assert!(!b.slide(Dir::Down));
        assert!(b.slide(Dir::Left)); assert!(b.slide(Dir::Right));
        assert!(b.solved());
        for _ in 0..3 { assert!(b.slide(Dir::Left)); }
        assert!(!b.slide(Dir::Left));
    }
    #[test] fn deterministic() { assert_eq!(scramble(27, 24), scramble(27, 24)); }
    #[test] fn all_scrambles_are_reversible() {
        for seed in 0..100 {
            for steps in [1, 2, 24, 100, 1000] {
                let (mut b, path) = scramble(seed, steps);
                assert!(!b.solved());
                let mut values = b.tiles; values.sort();
                assert_eq!(values, [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]);
                assert!(path.windows(2).all(|p| p[0].opposite() != p[1]));
                for d in path.iter().rev() { assert!(b.slide(d.opposite())); }
                assert!(b.solved());
            }
        }
    }
    #[test] fn distance_counts_tiles_not_blank() {
        let mut b = Board::goal();
        assert_eq!(b.distance(), 0);
        b.slide(Dir::Up);
        assert_eq!(b.distance(), 1);
    }
    #[test] fn interactive_undo_and_invalid_move() {
        let mut b = Board::goal();
        b.slide(Dir::Left);
        let mut out = Vec::new();
        play(b, &b"d\nu\nz\nr\n"[..], &mut out).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains("That move hits an edge."));
        assert!(s.contains("Moves: 0 |"));
        assert!(s.ends_with("Solved!\n"));
    }
    #[test] fn demo_and_invalid_input() {
        let mut out = Vec::new();
        run(&["--demo".into()], &b""[..], &mut out).unwrap();
        assert!(String::from_utf8(out).unwrap().ends_with("Replay restored all 15 tiles.\n"));
        assert!(run(&["27".into(), "0".into()], &b""[..], Vec::new()).is_err());
    }
}
