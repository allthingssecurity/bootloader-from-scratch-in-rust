# A Bootloader from Scratch in Rust: the code

This is the code for the book **A Bootloader from Scratch in Rust: From the power button to a running Linux, one small
step at a time**, by Shashank Mohan Jain.

The bootloader is called **flint**. The firmware of a PC starts it, and it shows a menu, reads its settings from the
disk and starts what you choose: a tiny kernel of our own, called **spark**, or Linux. Later it starts only files that
we have signed, and goes back to the old system when a new one fails three times.

flint uses no libraries from other people. It is written for UEFI on 64-bit PCs.

**Everything runs in QEMU, a pretend PC in a window.** Nothing changes in the way your own computer starts. This code
is for learning. It has not been tried on a physical PC, and nobody has audited it.

## Try it

You need git, Rust from [rustup](https://rustup.rs), and QEMU with its UEFI firmware (`brew install qemu` on a
Mac, `sudo apt install qemu-system-x86 ovmf openssl` on Ubuntu). The checks passed on macOS on an Apple M-series Mac,
and on Ubuntu 24.04 without a screen. On Linux the window itself has not been seen by us.

```
git clone https://github.com/allthingssecurity/bootloader-from-scratch-in-rust.git
cd bootloader-from-scratch-in-rust/code
cargo run -- get-linux
cargo run -- start
```

`get-linux` fetches a kernel and an initial disk from Alpine Linux and checks that they are the right files. `start`
builds everything and opens the pretend PC. Choose with the arrow keys and Enter.

| Command | What it does |
|---|---|
| `cargo run -- start` | builds flint and starts the pretend PC |
| `cargo run -- check` | plays the scenes of the chapter without a window and says which went well |
| `cargo run -- get-linux` | fetches Linux, from chapter 7 |
| `cargo run -- sign` | makes a signed copy of the disk, from chapter 8 (needs `openssl`) |
| `cargo run -- secure` | starts the signed copy, with a firmware that checks signatures |
| `cargo run -- spoil FILE` | changes one bit of a signed file; the same command changes it back |
| `cargo run -- update` | puts a second system beside the first, from chapter 9 |

The first `sign` makes a key of your own in `code/keys`. `library.key` is secret. Git ignores that folder.

## One tag for each chapter

`git checkout ch05` gives the code as it stands at the end of chapter 5.

| Tag | Chapter | What is new |
|---|---|---|
| `ch01` | The first second | no code yet |
| `ch02` | Hello, with nothing underneath | a program that the firmware starts |
| `ch03` | A menu | arrow keys and a countdown |
| `ch04` | Reading the disk | the menu comes from `flint.txt` |
| `ch05` | A program in memory | spark, a tiny kernel, is put in its place and started |
| `ch06` | The firmware steps aside | the goodbye to the firmware, and a picture |
| `ch07` | Linux | flint starts Linux |
| `ch08` | Only what we signed | signatures and fingerprints |
| `ch09` | Two copies | an old and a new system, and a count of tries |
| `ch10` | The loaders you already own | no new code |

## What is where

- `code/flint`: the bootloader.
- `code/spark`: the tiny kernel.
- `code/lab`: the program behind `cargo run`. It builds the disk and starts QEMU.
- `code/disk`: the disk of the pretend PC, an ordinary folder.
- `code/chNN-*/run.sh`: writes the outputs that the chapter prints to `results/raw/`.

MIT licence, see `LICENSE`.
