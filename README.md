# Advent of Code 2026

The current repository contains my solutions to [Advent of Code 2026](https://adventofcode.com/2026). 

## Directory Structure

```text
2026/
├── Cargo.lock
├── Cargo.toml
├── README.md
├── inputs/
│   ├── 01-input
│   ├── 02-input
│   └── ...
└── src/
    ├── lib.rs
    ├── main.rs
    ├── utils.rs
    └── bin/
        ├── day01.rs
        ├── day02.rs
        └── ...
```

`inputs` contains the challenges' inputs, each in a separate text file, while `src` contains the solution implementations (`src/bin/`) and common utilties.

## Overview

The repository is a single cargo project where every day's solution is a separate binary that runs both parts and prints the results. The day binaries are mostly self-contained, but some common utilities are found in `utils.rs`, including a common run_wrapper and the common interface to all solutions.

## How to use this repository

I solved these problems mostly for fun, so feel free to take some inspiration, but mine are probably not the best solutions, and they aren't thoroughly commented either. Additionally, while the code in this repository correctly solves the challenges of the calendar, I encourage you to try and come up with the solutions yourself, as it can be very useful and very entertaining.

### Quickstart

The code can be run with cargo with the following command:

```bash
cargo run --bin dayXX
```

where `dayXX` is replaced by the specific binary (e.g. day01, day02, ...)