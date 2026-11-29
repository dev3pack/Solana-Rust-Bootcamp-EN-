pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

pub fn sol_to_lamports(sol: u64) -> u64 {
    sol * LAMPORTS_PER_SOL
}

pub fn lamports_to_sol(lamports: u64) -> u64 {
    lamports / LAMPORTS_PER_SOL
}

pub fn apply_bonus(balance: u64, bonus: u64) -> u64 {
    balance + bonus
}

pub fn double(value: u64) -> u64 {
    let value = value * 2;
    value
}

pub fn is_empty(balance: u64) -> bool {
    balance == 0
}