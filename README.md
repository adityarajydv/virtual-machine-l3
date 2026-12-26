# LC-3 Virtual Machine in Rust (`lc3-vm`)

A clean, modular, zero-dependency implementation of the **LC-3 (Little Computer 3)** 16-bit educational computer architecture written in idiomatic **Rust**.

---

## Hardware Specification Simulated

| Component | Specification |
| :--- | :--- |
| **Word Size** | 16-bit unsigned/two's-complement words (`u16`) |
| **Address Space** | 65,536 words (`0x0000`–`0xFFFF`, 128 KB total, word-addressed) |
| **Default User `PC`** | `0x3000` (`0x0000`–`0x2FFF` reserved for trap/interrupt vectors & OS) |
| **Registers** | 8 General-Purpose (`R0`–`R7`), 1 Program Counter (`PC`), 1 Condition Flag (`COND`: `N`, `Z`, `P`) |
| **Instruction Set** | 16 opcodes (4-bit opcode `[15:12]` + 12-bit operand payload `[11:0]`) |
| **Endianness** | Big-endian `.obj` binary format (2-byte origin address header + 16-bit words) |
| **Memory-Mapped I/O** | `KBSR` (`0xFE00`, keyboard status) and `KBDR` (`0xFE02`, keyboard data) |
| **TRAP Vectors** | `GETC` (`0x20`), `OUT` (`0x21`), `PUTS` (`0x22`), `IN` (`0x23`), `PUTSP` (`0x24`), `HALT` (`0x25`) |

---

## Commands to Build, Run, and Check the VM

```zsh
# 1. Fast type & syntax check (fastest way to verify code compiles)
cargo check

# 2. Run all active unit tests, integration tests, and doc-tests
cargo test

# 3. Run tests for a specific module (e.g., CPU or bit utilities)
cargo test --test cpu_tests
cargo test --test utils_tests

# 4. Build the debug binary (outputs target/debug/lc3-vm)
cargo build

# 5. Run the VM CLI binary
cargo run

# (Once CLI + loader are implemented in Module 5, run LC-3 programs with:)
# cargo run -- examples/hello.obj
```

---

## Project Layout

See **[folderStructure.md](./folderStructure.md)** for the full annotated file tree:

- `src/lib.rs` — Library crate root (`lc3_vm`) exposing all VM subsystems
- `src/main.rs` — Thin CLI binary entry point (`lc3-vm`)
- `src/constants.rs` & `src/error.rs` — Architectural constants and unified `VmError` / `Result<T>`
- `src/utils.rs` — Two's-complement `sign_extend` and `extract_bits` helpers
- `src/cpu.rs` — `Cpu`, `Register` (`R0`–`R7`), `ConditionFlag` (`Pos`, `Zro`, `Neg`)
- `src/memory.rs` — 65,536-word RAM + `KBSR`/`KBDR` memory-mapped keyboard handling
- `src/terminal.rs` — `IoDevice` trait (real terminal + test mocks) & POSIX `RawModeGuard`
- `src/instruction.rs` & `src/instructions/*.rs` — Opcode decoder + 14 modular per-opcode handlers
- `src/loader.rs` — Big-endian `.obj` image loader
- `src/trap.rs` — System call routines (`0x20`–`0x25`)
- `src/vm.rs` — Fetch -> Decode -> Execute machine loop
- `tests/` — Modular integration test suites
- `docs/` — Architecture, instruction encodings, memory map, and TRAP reference docs
- `examples/` — Sample `.obj` LC-3 binary programs (`hello.obj`, `countdown.obj`, `echo.obj`)

---

## Complete Development Roadmap

### Phase 0: Rust Architecture & Project Scaffolding
- [x] Folder structure ([folderStructure.md](./folderStructure.md))
- [x] Configure zero-dependency `Cargo.toml` and Rust `.gitignore`
- [x] Skeleton structure, `IoDevice` abstraction, and integration test harness ([SKELETON_GUIDE.md](./SKELETON_GUIDE.md))

### Phase 1: Foundation — Bit Utilities, CPU State & Opcode Decoding
- [x] Implement `sign_extend` and `extract_bits` with doc-tests (`src/utils.rs`)
- [x] Implement `Cpu` registers (`R0`–`R7`, `PC`), `ConditionFlag` (`N/Z/P`), and `update_flags` (`src/cpu.rs`)
- [x] Implement 4-bit `Opcode` enum and `decode_opcode` (`src/instruction.rs`)
- [x] Verify with `tests/utils_tests.rs` and `tests/cpu_tests.rs` (9/9 passing)

### Phase 2: Memory Subsystem & Raw Terminal I/O *(Next Up)*
- [ ] Implement POSIX `termios` `RawModeGuard` (restores terminal on `Drop`) and non-blocking `stdin` key polling (`src/terminal.rs`)
- [ ] Add `MockIo` test double implementing `IoDevice` for deterministic automated tests
- [ ] Implement 65,536-word `Memory` with `MR_KBSR` (`0xFE00`) / `MR_KBDR` (`0xFE02`) MMIO interception (`src/memory.rs`)
- [ ] Enable and pass `tests/memory_tests.rs`

### Phase 3: Big-Endian `.obj` Binary Loader
- [ ] Implement `load_image_bytes` and `load_image_file` parsing 16-bit big-endian origin header and payload (`src/loader.rs`)
- [ ] Validate bounds checking (preventing address wrap/overflow past `0xFFFF`) and malformed odd-byte files
- [ ] Enable and pass `tests/loader_tests.rs`

### Phase 4: LC-3 Instruction Set Implementation (`src/instructions/`)
- [ ] **Arithmetic & Bitwise**: `ADD` (`add.rs`), `AND` (`and.rs`), `NOT` (`not.rs`)
- [ ] **Control Flow & Subroutines**: `BR` (`br.rs`), `JMP`/`RET` (`jmp.rs`), `JSR`/`JSRR` (`jsr.rs`)
- [ ] **Memory Loads & Effective Address**: `LD` (`ld.rs`), `LDI` (`ldi.rs`), `LDR` (`ldr.rs`), `LEA` (`lea.rs`)
- [ ] **Memory Stores**: `ST` (`st.rs`), `STI` (`sti.rs`), `STR` (`str_op.rs`)
- [ ] **Central Dispatcher & Faults**: Wire `src/instructions/mod.rs` and reject `RTI`/`RES` with `VmError::UnsupportedOpcode`
- [ ] Enable and pass comprehensive per-opcode tests in `tests/instructions_tests.rs`

### Phase 5: TRAP Routines, VM Execution Loop, CLI & Example Programs
- [ ] Implement TRAP handlers `GETC`, `OUT`, `PUTS`, `IN`, `PUTSP`, and `HALT` (`src/trap.rs` & `src/instructions/trap_instr.rs`)
- [ ] Implement `Vm::step()`, `Vm::run()`, and `Vm::load_image()` (`src/vm.rs`)
- [ ] Wire CLI argument parsing, raw terminal guard, and exit codes in `src/main.rs`
- [ ] Generate binary examples (`examples/hello.obj`, `examples/countdown.obj`, `examples/echo.obj`) and run end-to-end tests (`tests/vm_integration_tests.rs`)
- [ ] Complete architectural reference docs under `docs/`

### Phase 6: Future Enhancements ("Building Something Better")
- [ ] **Disassembler & Execution Tracer**: Decode `u16` words back into human-readable LC-3 assembly (`ADD R1, R1, #-1`) during `--trace` mode
- [ ] **Built-in LC-3 Assembler (`lc3-asm`)**: Assemble `.asm` source files (labels, `.ORIG`, `.FILL`, `.STRINGZ`, `.BLKW`) directly into `.obj` files
- [ ] **Interactive Step Debugger / TUI**: Single-step instructions, set breakpoints, inspect `R0`–`R7`/`PC`/`COND`, and browse live RAM pages
- [ ] **Classic 2048 & Rogue LC-3 Games Verification**: Run full real-world compiled C/ASM LC-3 games in the terminal
