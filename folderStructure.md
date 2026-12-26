virtual-machine-l3/
│
├── Cargo.toml                    # Crate manifest, metadata, and dependencies
├── README.md                     # Project overview, commands, and complete roadmap
├── SKELETON_GUIDE.md             # Architectural guide to the scaffolded Rust skeleton
├── LICENSE
│
├── src/
│   ├── main.rs                   # CLI entry point (arg parsing, raw terminal setup, VM launch)
│   ├── lib.rs                    # Library root exposing modules for CLI and integration tests
│   │
│   ├── constants.rs              # Architectural constants (MEMORY_MAX, PC_START, MMIO addresses)
│   ├── error.rs                  # VmError enum and Result type alias
│   ├── utils.rs                  # Sign extension (sign_extend) and bit-field extraction helpers
│   ├── cpu.rs                    # Registers (R0-R7, PC, COND), ConditionFlag, and flag updates
│   ├── memory.rs                 # 65,536-word (u16) address space + KBSR/KBDR MMIO handling
│   ├── terminal.rs               # IoDevice trait + RAII raw-terminal guard (Drop restores termios)
│   ├── instruction.rs            # Opcode enum, decoding, and TryFrom<u16>
│   ├── loader.rs                 # Big-endian .obj binary loader (u16::from_be_bytes)
│   ├── trap.rs                   # TrapCode enum (GETC, OUT, PUTS, IN, PUTSP, HALT) & handlers
│   ├── vm.rs                     # Main VM struct and Fetch -> Decode -> Execute cycle
│   │
│   └── instructions/
│       ├── mod.rs                # Opcode dispatcher (handles RTI/RES faults + routes opcodes)
│       ├── add.rs                # ADD  (register & immediate5 modes)
│       ├── and.rs                # AND  (register & immediate5 modes)
│       ├── not.rs                # NOT  (bitwise complement)
│       ├── br.rs                 # BR   (conditional branch on N/Z/P flags)
│       ├── jmp.rs                # JMP & RET
│       ├── jsr.rs                # JSR & JSRR (subroutine calls)
│       ├── ld.rs                 # LD   (PC-relative load)
│       ├── ldi.rs                # LDI  (indirect load)
│       ├── ldr.rs                # LDR  (base + offset6 load)
│       ├── lea.rs                # LEA  (load effective address)
│       ├── st.rs                 # ST   (PC-relative store)
│       ├── sti.rs                # STI  (indirect store)
│       ├── str_op.rs             # STR  (base + offset6 store; named str_op to avoid shadowing `str`)
│       └── trap_instr.rs         # TRAP instruction wrapper (saves PC/R7 and invokes trap handler)
│
├── examples/
│   ├── hello.obj                 # Prints "Hello, LC-3!" and halts
│   ├── countdown.obj             # Counts down using loop + conditional branching
│   └── echo.obj                  # Reads keyboard input and echoes characters back
│
├── docs/
│   ├── architecture.md           # LC-3 CPU, registers, condition flags, and execution cycle
│   ├── instruction_set.md        # 16-bit instruction encodings and opcode behavior
│   ├── memory_map.md             # Address space layout and memory-mapped I/O (KBSR/KBDR)
│   └── traps.md                  # TRAP vector table and system routine specifications
│
└── tests/
    ├── utils_tests.rs            # Sign-extension and bit extraction tests
    ├── cpu_tests.rs              # Register read/write and N/Z/P flag transition tests
    ├── memory_tests.rs           # Memory read/write and MMIO tests
    ├── loader_tests.rs           # Big-endian .obj origin and payload loading tests
    ├── instructions_tests.rs     # Per-opcode unit/behavior tests
    └── vm_integration_tests.rs   # End-to-end program execution tests with mock I/O
