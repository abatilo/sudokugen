use rand::seq::SliceRandom;
use rand::thread_rng;
use std::env;
use std::process;
use std::thread;
use std::sync::mpsc;
use std::fs::File;
use std::io::{Write, BufWriter};

const SIZE: usize = 9;
const EMPTY: u8 = 0;

type Board = [[u8; SIZE]; SIZE];


fn board_to_line(board: &Board) -> String {
    board.iter()
        .flat_map(|row| row.iter())
        .map(|&cell| if cell == 0 { '.' } else { (b'0' + cell) as char })
        .collect()
}

fn board_to_pretty_string(board: &Board) -> String {
    let mut s = String::new();
    for (i, row) in board.iter().enumerate() {
        if i % 3 == 0 && i != 0 {
            s.push_str("------+-------+------\n");
        }
        for (j, &cell) in row.iter().enumerate() {
            if j % 3 == 0 && j != 0 {
                s.push_str("| ");
            }
            if cell == 0 {
                s.push_str(". ");
            } else {
                s.push_str(&format!("{} ", cell));
            }
        }
        s.push('\n');
    }
    s
}

fn is_valid(board: &Board, row: usize, col: usize, num: u8) -> bool {
    for i in 0..SIZE {
        if board[row][i] == num || board[i][col] == num {
            return false;
        }
    }
    let box_row = row / 3 * 3;
    let box_col = col / 3 * 3;
    for i in 0..3 {
        for j in 0..3 {
            if board[box_row + i][box_col + j] == num {
                return false;
            }
        }
    }
    true
}

/// Backtracking solver, returns number of solutions up to max_solutions
fn solve_count(board: &mut Board, max_solutions: usize) -> usize {
    solve_count_inner(board, max_solutions, 0, 0)
}

/// Solve the board and fill it with the unique solution (if one exists).
/// Returns true if a unique solution was found and board is filled with it.
fn solve_unique(board: &mut Board) -> bool {
    solve_unique_inner(board, 0, 0)
}

fn solve_unique_inner(board: &mut Board, row: usize, col: usize) -> bool {
    let mut r = row;
    let mut c = col;
    while r < SIZE && board[r][c] != EMPTY {
        c += 1;
        if c == SIZE {
            c = 0;
            r += 1;
        }
        if r == SIZE {
            return true;
        }
    }
    if r == SIZE {
        return true;
    }
    for num in 1..=9 {
        if is_valid(board, r, c, num) {
            board[r][c] = num;
            if solve_unique_inner(board, r, c) {
                return true;
            }
            board[r][c] = EMPTY;
        }
    }
    false
}

fn solve_count_inner(board: &mut Board, max_solutions: usize, row: usize, col: usize) -> usize {
    let mut r = row;
    let mut c = col;
    while r < SIZE && board[r][c] != EMPTY {
        c += 1;
        if c == SIZE {
            c = 0;
            r += 1;
        }
        if r == SIZE {
            return 1;
        }
    }
    if r == SIZE {
        return 1;
    }
    let mut count = 0;
    for num in 1..=9 {
        if is_valid(board, r, c, num) {
            board[r][c] = num;
            count += solve_count_inner(board, max_solutions, r, c);
            if count >= max_solutions {
                board[r][c] = EMPTY;
                return count;
            }
            board[r][c] = EMPTY;
        }
    }
    count
}

// Fill the board completely with a valid solution
fn fill_board(board: &mut Board) -> bool {
    let mut nums: Vec<u8> = (1..=9).collect();
    fill_board_inner(board, 0, 0, &mut nums)
}

fn fill_board_inner(board: &mut Board, row: usize, col: usize, nums: &mut Vec<u8>) -> bool {
    let mut r = row;
    let mut c = col;
    while r < SIZE && board[r][c] != EMPTY {
        c += 1;
        if c == SIZE {
            c = 0;
            r += 1;
        }
        if r == SIZE {
            return true;
        }
    }
    if r == SIZE {
        return true;
    }
    let mut rng = thread_rng();
    nums.shuffle(&mut rng);
    for &num in nums.clone().iter() {
        if is_valid(board, r, c, num) {
            board[r][c] = num;
            if fill_board_inner(board, r, c, nums) {
                return true;
            }
            board[r][c] = EMPTY;
        }
    }
    false
}

/// Remove numbers from the board to create a puzzle with a unique solution.
/// Leaves exactly `starting_cells` non-empty cells.
fn make_puzzle(board: &mut Board, starting_cells: usize) {
    let mut cells: Vec<(usize, usize)> = (0..SIZE)
        .flat_map(|i| (0..SIZE).map(move |j| (i, j)))
        .collect();
    let mut rng = thread_rng();
    cells.shuffle(&mut rng);

    let mut removed = 0;
    let max_remove = SIZE * SIZE - starting_cells;
    for &(row, col) in &cells {
        if removed >= max_remove {
            break;
        }
        let backup = board[row][col];
        board[row][col] = EMPTY;
        let mut board_copy = *board;
        let solutions = solve_count(&mut board_copy, 2);
        if solutions != 1 {
            board[row][col] = backup;
        } else {
            removed += 1;
        }
    }
}

fn main() {
    // Usage: program [count] [threads]
    // count: number of boards to generate for each starting_cells value (default 1)
    // threads: number of threads to use (default: number of logical CPUs)
    let args: Vec<String> = env::args().collect();

    let count = if args.len() > 1 {
        match args[1].parse::<usize>() {
            Ok(n) if n >= 1 => n,
            _ => {
                eprintln!(
                    "Usage: {} [count] [threads]\n  count: number of boards to generate for each starting_cells value (default 1)\n  threads: number of threads to use (default: number of logical CPUs)",
                    args[0]
                );
                process::exit(1);
            }
        }
    } else {
        1
    };

    let num_threads = if args.len() > 2 {
        match args[2].parse::<usize>() {
            Ok(n) if n >= 1 => n,
            _ => {
                eprintln!(
                    "Usage: {} [count] [threads]\n  count: number of boards to generate for each starting_cells value (default 1)\n  threads: number of threads to use (default: number of logical CPUs)",
                    args[0]
                );
                process::exit(1);
            }
        }
    } else {
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    };

    let (tx, rx) = mpsc::channel();

    let min_starting_cells = 17;
    let max_starting_cells = 80;
    let total_jobs = (min_starting_cells..=max_starting_cells).count() * count;

    for thread_id in 0..num_threads {
        let tx = tx.clone();
        let count = count;
        let num_threads = num_threads;
        thread::spawn(move || {
            for (job_idx, starting_cells) in (min_starting_cells..=max_starting_cells).enumerate() {
                for i in (thread_id..count).step_by(num_threads) {
                    let mut board = [[EMPTY; SIZE]; SIZE];
                    fill_board(&mut board);
                    make_puzzle(&mut board, starting_cells);

                    // Solve the puzzle to get the solution in 81-char format
                    let mut board_for_solution = board;
                    // Actually solve the puzzle and fill board_for_solution with the solution
                    solve_unique(&mut board_for_solution);

                    // The global index for this result
                    let global_idx = job_idx * count + i;
                    tx.send((global_idx, starting_cells, board, board_for_solution)).expect("Failed to send board");
                }
            }
        });
    }

    drop(tx); // Close the sending side

    let mut results: Vec<Option<(usize, Board, Board)>> = vec![None; total_jobs];
    for (global_idx, starting_cells, board, solution) in rx {
        results[global_idx] = Some((starting_cells, board, solution));
    }

    // Define difficulty thresholds (inclusive)
    let difficulties = [
        ("kids.csv", 63),
        ("easy.csv", 45),
        ("medium.csv", 36),
        ("hard.csv", 27),
        ("insane.csv", 17),
    ];

    use std::collections::HashMap;
    let mut writers: HashMap<&str, BufWriter<File>> = HashMap::new();

    // Create all files and write headers
    for (filename, _) in &difficulties {
        let file = File::create(filename).unwrap_or_else(|_| panic!("Could not create {}", filename));
        let mut writer = BufWriter::new(file);
        writeln!(
            writer,
            "starting_cells,puzzle,puzzle_pretty,solution,solution_pretty"
        ).expect("Failed to write header");
        writers.insert(*filename, writer);
    }

    // Helper to get the filename for a given starting_cells
    fn filename_for_starting_cells<'a>(starting_cells: usize, difficulties: &'a [(&'a str, usize)]) -> &'a str {
        for (filename, threshold) in difficulties {
            if starting_cells >= *threshold {
                return filename;
            }
        }
        // Fallback, should not happen
        "insane.csv"
    }

    for maybe_tuple in results.into_iter() {
        if let Some((starting_cells, board, solution)) = maybe_tuple {
            let puzzle_line = board_to_line(&board);
            let puzzle_pretty = board_to_pretty_string(&board).replace('\n', "\\n");
            let solution_line = board_to_line(&solution);
            let solution_pretty = board_to_pretty_string(&solution).replace('\n', "\\n");

            let filename = filename_for_starting_cells(starting_cells, &difficulties);
            let writer = writers.get_mut(filename).expect("Writer not found for difficulty");
            writeln!(
                writer,
                "{},{},{},{},{}",
                starting_cells,
                puzzle_line,
                puzzle_pretty,
                solution_line,
                solution_pretty
            ).expect("Failed to write row");
        }
    }

    println!(
        "Wrote {} board(s) to multiple CSVs ({} for each starting_cells value from 17 to 80)",
        total_jobs, count
    );
}
