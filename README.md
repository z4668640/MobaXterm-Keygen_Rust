# MobaXterm License Generator (Rust)

A simple command-line tool to generate a `Custom.mxtpro` license file for MobaXterm, written in Rust.  

This program was converted from the program created by the author Double Sine.  

## Features

- Generate Professional license for MobaXterm
- Lightweight and fast (compiled native binary)
- No dependencies required at runtime

## Build

Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed.

```bash
# Clone the repository
git clone https://github.com/z4668640/MobaXterm-Keygen_Rust.git
cd MobaXterm-Keygen_Rust

# Build the release version (optimized binary)
cargo build --release
```

After a successful build, the executable will be located at `target/release/`:
- On Windows: `target\release\MobaXterm-Keygen.exe`

## Usage

Navigate to the `target/release` directory and run the executable with the required arguments:

```bash
cd target/release
./MobaXterm-Keygen -n "Your Name" -v "Version"
```

Or run it directly from the project root without changing directory:

```bash
./target/release/MobaXterm-Keygen -n "Your Name" -v "Version"
```

### Arguments

| Short | Long         | Description                          | Required |
|-------|--------------|--------------------------------------|----------|
| `-n`  | `--username` | Name to be licensed to               | Yes      |
| `-v`  | `--version`  | MobaXterm version (e.g., `23.4`)     | Yes      |

### Example

```bash
./target/release/MobaXterm-Keygen -n "John Doe" -v "23.4"
```

This will generate a file named `Custom.mxtpro` in the **current working directory** (where you run the command).

## Installation of License

1. Close MobaXterm if it is running.
2. Copy the generated `Custom.mxtpro` file to the MobaXterm installation directory (e.g., `C:\Program Files (x86)\Mobatek\MobaXterm`).
3. Restart MobaXterm – the license will be automatically loaded, and the software will become Professional edition.

## Notes

- This tool is for educational purposes only. Please support the official software.
- If you already have a `Custom.mxtpro` file, make a backup before replacing it.

## License

GPLv3
