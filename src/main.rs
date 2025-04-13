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

fn print_board(board: &Board) {
    for (i, row) in board.iter().enumerate() {
        if i % 3 == 0 && i != 0 {
            println!("------+-------+------");
        }
        for (j, &cell) in row.iter().enumerate() {
            if j % 3 == 0 && j != 0 {
                print!("| ");
            }
            if cell == 0 {
                print!(". ");
            } else {
                print!("{} ", cell);
            }
        }
        println!();
    }
}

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

// Backtracking solver, returns number of solutions up to max_solutions
fn solve_count(board: &mut Board, max_solutions: usize) -> usize {
    solve_count_inner(board, max_solutions, 0, 0)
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
    // Usage: program [starting_cells] [count] [threads]
    // starting_cells: 17-81 (default 80)
    // count: number of boards to generate (default 1)
    // threads: number of threads to use (default: number of logical CPUs)
    let args: Vec<String> = env::args().collect();
    let starting_cells = if args.len() > 1 {
        match args[1].parse::<usize>() {
            Ok(n) if n >= 17 && n <= SIZE * SIZE => n,
            _ => {
                eprintln!(
                    "Usage: {} [starting_cells] [count] [threads]\n  starting_cells: 17-81 (default 80)\n  count: number of boards to generate (default 1)\n  threads: number of threads to use (default: number of logical CPUs)",
                    args[0]
                );
                process::exit(1);
            }
        }
    } else {
        80
    };

    let count = if args.len() > 2 {
        match args[2].parse::<usize>() {
            Ok(n) if n >= 1 => n,
            _ => {
                eprintln!(
                    "Usage: {} [starting_cells] [count] [threads]\n  starting_cells: 17-81 (default 80)\n  count: number of boards to generate (default 1)\n  threads: number of threads to use (default: number of logical CPUs)",
                    args[0]
                );
                process::exit(1);
            }
        }
    } else {
        1
    };

    let num_threads = if args.len() > 3 {
        match args[3].parse::<usize>() {
            Ok(n) if n >= 1 => n,
            _ => {
                eprintln!(
                    "Usage: {} [starting_cells] [count] [threads]\n  starting_cells: 17-81 (default 80)\n  count: number of boards to generate (default 1)\n  threads: number of threads to use (default: number of logical CPUs)",
                    args[0]
                );
                process::exit(1);
            }
        }
    } else {
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    };

    let (tx, rx) = mpsc::channel();

    for thread_id in 0..num_threads {
        let tx = tx.clone();
        let starting_cells = starting_cells;
        let count = count;
        let num_threads = num_threads;
        thread::spawn(move || {
            for i in (thread_id..count).step_by(num_threads) {
                let mut board = [[EMPTY; SIZE]; SIZE];
                fill_board(&mut board);
                let mut solution = board;
                make_puzzle(&mut board, starting_cells);

                // Solve the puzzle to get the solution in 81-char format
                let mut board_for_solution = board;
                solve_count(&mut board_for_solution, 1);

                tx.send((i, board, board_for_solution)).expect("Failed to send board");
            }
        });
    }

    drop(tx); // Close the sending side

    let mut results: Vec<Option<(Board, Board)>> = vec![None; count];
    for (i, board, solution) in rx {
        results[i] = Some((board, solution));
    }

    let file = File::create("sudoku_boards.csv").expect("Could not create sudoku_boards.csv");
    let mut writer = BufWriter::new(file);

    // Write CSV header
    writeln!(
        writer,
        "starting_cells,puzzle,puzzle_pretty,solution,solution_pretty"
    ).expect("Failed to write header");

    for (i, maybe_pair) in results.into_iter().enumerate() {
        if let Some((board, solution)) = maybe_pair {
            let puzzle_line = board_to_line(&board);
            let puzzle_pretty = board_to_pretty_string(&board).replace('\n', "\\n");
            let solution_line = board_to_line(&solution);
            let solution_pretty = board_to_pretty_string(&solution).replace('\n', "\\n");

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

    println!("Wrote {} board(s) to sudoku_boards.csv", count);
}
