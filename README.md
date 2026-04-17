# Guessing Game

A simple number guessing game written in Rust.

## Description

The program generates a random number between 1 and 100, and prompts the user to guess it. After each guess, the program tells you whether your guess was too low, too high, or correct. The game ends when you guess the correct number.

## Requirements

- Rust (installed via [rustup](https://rustup.rs/))

## Installation

Clone the repository and navigate to the project directory:

```bash
cd guessing_game
```

## Building

To build the project:

```bash
cargo build
```

## Running

To run the game directly:

```bash
cargo run
```

Or run the compiled binary:

```bash
./target/debug/guessing_game
```

## Dependencies

- [rand](https://crates.io/crates/rand) - Random number generation
