use rand::seq::SliceRandom;
use rand::thread_rng;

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

// Remove numbers from the board to create a puzzle with a unique solution
fn make_puzzle(board: &mut Board) {
    let mut cells: Vec<(usize, usize)> = (0..SIZE)
        .flat_map(|i| (0..SIZE).map(move |j| (i, j)))
        .collect();
    let mut rng = thread_rng();
    cells.shuffle(&mut rng);

    for &(row, col) in &cells {
        let backup = board[row][col];
        board[row][col] = EMPTY;
        let mut board_copy = *board;
        let solutions = solve_count(&mut board_copy, 2);
        if solutions != 1 {
            board[row][col] = backup;
        }
    }
}

fn main() {
    let mut board = [[EMPTY; SIZE]; SIZE];
    fill_board(&mut board);
    make_puzzle(&mut board);
    println!("Generated Sudoku puzzle (unique solution):");
    print_board(&board);
}
