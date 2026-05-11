# NES Emulator for M5Stack CoreS3: Development Design

## Goal

Build a Rust NES emulator for M5Stack CoreS3 with this initial target:

- Hardware: M5Stack CoreS3, microSD card, custom 8-button controller.
- ROM format: iNES 1.0.
- Mapper: Mapper 0 / NROM first.
- Video: 256x240 NES output centered on the CoreS3 320x240 LCD.
- Audio: disabled in the first milestone.
- Target performance: playable first, then optimize toward 60 FPS.

The emulator core must remain portable. CoreS3-specific code should live outside
the emulator core.

## Workspace Layout

```text
rust-demo/
  Cargo.toml
  docs/
    development-design.md
  crates/
    nes-core/
      Cargo.toml
      src/
        lib.rs
        bus.rs
        clock.rs
        controller.rs
        error.rs
        cpu/
          mod.rs
          opcode.rs
          addr_mode.rs
          flags.rs
        ppu/
          mod.rs
          registers.rs
          palette.rs
          frame.rs
          render.rs
        cartridge/
          mod.rs
          ines.rs
        mapper/
          mod.rs
          nrom.rs
    host-runner/
      Cargo.toml
      src/
        main.rs
    cores3-app/
      Cargo.toml
      src/
        main.rs
        display.rs
        input.rs
        rom.rs
        platform.rs
```

`nes-core` must not depend on ESP-IDF, CoreS3, LCD, SD card, heap allocation
that is hard to control, or host windowing libraries.

## Crate Responsibilities

### `nes-core`

Pure emulator library.

Responsibilities:

- Parse iNES ROM data.
- Own CPU, PPU, controller, cartridge, mapper state.
- Execute CPU instructions and PPU cycles.
- Produce video as RGB565 pixels or NES palette indices through a small output
  interface.
- Expose deterministic stepping APIs for tests and host tools.

Non-responsibilities:

- File I/O.
- LCD transfer.
- GPIO.
- Audio device output.
- ROM menu UI.

### `host-runner`

Development and verification tool for PC.

Responsibilities:

- Load `.nes` files from disk.
- Run `nes-core`.
- Dump frames to a simple output format at first, such as PPM.
- Later, optionally display a window and map keyboard input.

This crate is not part of the embedded firmware.

### `cores3-app`

Firmware entry point.

Responsibilities:

- Initialize CoreS3 peripherals.
- Mount/read microSD.
- Load ROM into internal RAM or PSRAM.
- Poll 8 GPIO buttons.
- Transfer rendered pixels to LCD.
- Later, drive I2S audio.

## Core Public API

Initial API target:

```rust
pub struct Nes {
    cpu: Cpu,
    ppu: Ppu,
    bus: Bus,
}

pub struct FrameInfo {
    pub frame_number: u64,
    pub cpu_cycles: u32,
    pub frame_ready: bool,
}

impl Nes {
    pub fn from_ines(rom: &[u8]) -> Result<Self, NesError>;
    pub fn reset(&mut self);
    pub fn set_controller1(&mut self, state: ControllerState);
    pub fn step_cpu(&mut self) -> u8;
    pub fn run_frame<V: VideoSink>(&mut self, video: &mut V) -> FrameInfo;
}

pub trait VideoSink {
    fn begin_frame(&mut self);
    fn push_scanline(&mut self, y: u16, pixels: &[u16; 256]);
    fn end_frame(&mut self);
}
```

Use RGB565 in the first embedded path because the LCD consumes RGB565. If host
tests need palette indices later, add a second sink rather than complicating the
first milestone.

## Memory Model

### CPU Address Map

Implement these ranges first:

| Range | Device |
|---|---|
| `0x0000..=0x07ff` | 2 KB internal RAM |
| `0x0800..=0x1fff` | Mirrors of internal RAM |
| `0x2000..=0x2007` | PPU registers |
| `0x2008..=0x3fff` | Mirrors of PPU registers |
| `0x4014` | OAM DMA |
| `0x4016` | Controller 1 |
| `0x4017` | Controller 2 stub |
| `0x4020..=0xffff` | Cartridge |

APU registers should be accepted as stubs initially. Writes should not panic.

### PPU Address Map

Implement these ranges first:

| Range | Device |
|---|---|
| `0x0000..=0x1fff` | CHR ROM/RAM through mapper |
| `0x2000..=0x2fff` | Nametable VRAM with mirroring |
| `0x3000..=0x3eff` | Mirror of `0x2000..=0x2eff` |
| `0x3f00..=0x3fff` | Palette RAM mirrors |

Support vertical and horizontal mirroring for Mapper 0.

## Cartridge and Mapper Design

### iNES Parser

`InesRom` should parse:

- Magic bytes: `NES<0x1a>`.
- PRG ROM size in 16 KB units.
- CHR ROM size in 8 KB units.
- Flags 6 and 7.
- Mapper number.
- Mirroring.
- Trainer presence.

Reject initially:

- Trainer ROMs.
- NES 2.0 headers.
- Mapper other than 0.

Keep errors explicit so unsupported ROMs fail clearly.

### Mapper Trait

```rust
pub trait Mapper {
    fn cpu_read(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, value: u8);
    fn ppu_read(&self, addr: u16) -> u8;
    fn ppu_write(&mut self, addr: u16, value: u8);
    fn mirroring(&self) -> Mirroring;
}
```

For Mapper 0:

- 16 KB PRG ROM mirrors into `0x8000..=0xffff`.
- 32 KB PRG ROM maps directly.
- CHR ROM is read-only.
- If CHR size is zero, allocate 8 KB CHR RAM.

## CPU Design

### CPU State

```rust
pub struct Cpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub p: StatusFlags,
    pub cycles: u64,
}
```

Reset:

- `sp = 0xfd`.
- Interrupt disable flag set.
- `pc` loaded from `0xfffc/0xfffd`.

### Instruction Implementation

Use a decode table:

```rust
pub struct Op {
    mnemonic: Mnemonic,
    mode: AddressMode,
    cycles: u8,
    page_cross_cycle: bool,
}
```

Implement official opcodes first. Keep illegal opcodes as `NesError` in host

## Current Implementation Snapshot

Last updated: 2026-05-11.

The repository currently builds as a Rust workspace with three crates:

- `nes-core`: portable emulator core.
- `host-runner`: PC-side ROM loader and development runner.
- `cores3-app`: placeholder firmware entry point.

Implemented in `nes-core`:

- iNES 1.0 parser for Mapper 0 / NROM.
- NROM PRG ROM mapping for 16 KiB mirrored and 32 KiB direct layouts.
- CHR ROM reads and CHR RAM writes when CHR size is zero.
- CPU RAM mirroring, PPU register mirroring, controller 1 reads, controller 2 stub.
- OAM DMA through CPU address `0x4014`.
- Official 6502 opcode coverage for the current CPU implementation, with illegal opcode errors.
- PPU register basics: `PPUCTRL`, `PPUMASK`, `PPUSTATUS`, `OAMADDR`, `OAMDATA`,
  `PPUSCROLL`, `PPUADDR`, and `PPUDATA`.
- VRAM nametable mirroring, palette RAM mirroring, and buffered PPUDATA reads.
- `VideoSink` frame output API producing 256x240 RGB565 scanlines.
- Basic background rendering from nametable, attribute table, pattern table, and palette RAM.
- Basic 8x8 sprite rendering from OAM, including palette selection, flipping, and priority.

Implemented in `host-runner`:

- ROM metadata loading and validation.
- Optional CPU stepping.
- Optional first-frame PPM dump:

```sh
cargo run -p host-runner -- path/to/game.nes --dump-frame frame.ppm
```

Validation status:

```sh
cargo fmt --check
cargo test
```

Both commands passed after the current implementation. The test suite currently covers iNES parsing,
NROM behavior, bus mirroring, controller reads, OAM DMA, CPU instructions, PPU register behavior,
frame scanline output, and basic sprite rendering.

## Known Limitations

- `run_frame` uses an approximate CPU-cycle budget per frame. It does not yet model PPU cycles,
  scanline timing, NMI timing, or CPU stalls from OAM DMA.
- Rendering is frame-snapshot based, not cycle-accurate. Mid-frame scroll, palette, OAM, and pattern
  changes are not represented correctly yet.
- Background scrolling uses the selected nametable but does not yet apply full `v/t/x` scroll behavior
  during rendering.
- Sprite rendering is limited to 8x8 sprites. 8x16 sprites, sprite zero hit, sprite overflow, and
  exact sprite evaluation behavior are not implemented.
- APU is stubbed. Audio is intentionally out of scope for the first milestone.
- `cores3-app` is still a placeholder and does not initialize CoreS3 peripherals.

## Recommended Next Steps

1. Add PPU timing state.

   Introduce PPU cycle/scanline/frame counters and step the PPU three times per CPU cycle. Use this
   to set/clear vblank at the correct scanlines and eventually trigger NMI.

2. Add NMI support.

   Implement CPU NMI entry and wire it to `PPUCTRL` bit 7 plus PPU vblank start. This is required
   for most real NROM games to progress correctly.

3. Account for OAM DMA CPU stalls.

   CPU writes to `0x4014` should stall for 513 or 514 CPU cycles depending on cycle parity. The
   current DMA copy is functionally correct for OAM contents but not timing-correct.

4. Improve scrolling.

   Use the PPU `v`, `t`, and `fine_x` state during background rendering, including coarse/fine scroll
   and nametable crossing.

5. Add 8x16 sprites and sprite zero hit.

   Sprite zero hit is a common dependency for game logic. Add targeted tests before relying on
   compatibility with commercial ROMs.

6. Expand host verification.

   Add a small test-ROM workflow or checked-in generated ROM fixtures, then compare frame hashes or
   selected pixels from `host-runner --dump-frame`.

7. Start `cores3-app` integration.

   Once NMI and basic PPU timing are in place, add CoreS3-specific modules for SD loading, controller
   GPIO polling, and LCD scanline/frame upload while keeping all emulator logic inside `nes-core`.
tests, but for firmware builds prefer a visible halt state instead of panic.

Initial CPU test priority:

1. Reset vector load.
2. Stack push/pop.
3. Branch page-cross cycles.
4. NMI handling.
5. OAM DMA stall accounting.

## PPU Design

### PPU State

Track registers:

- `PPUCTRL`
- `PPUMASK`
- `PPUSTATUS`
- `OAMADDR`
- `PPUSCROLL`
- `PPUADDR`
- `PPUDATA`

Track internal state:

- VRAM address `v`.
- Temp address `t`.
- Fine X scroll `x`.
- Write toggle `w`.
- Read buffer for `PPUDATA`.
- OAM `[u8; 256]`.
- Palette RAM `[u8; 32]`.
- Nametable VRAM `[u8; 2048]`.
- Current scanline and dot.
- Frame number.

### Rendering Stages

Milestone 1 renderer can be frame-level and approximate:

- At vblank, render the whole frame from current nametables.
- Draw background.
- Draw sprites after background.
- Ignore exact sprite evaluation timing.

Milestone 2 renderer should move toward scanline timing:

- Advance PPU 3 cycles per CPU cycle.
- Set vblank at the correct scanline.
- Trigger NMI from PPU to CPU.
- Render/push scanlines as they become available.

### LCD Output Strategy

CoreS3 LCD is 320x240. NES output is 256x240.

Layout:

- X offset: 32 pixels.
- Y offset: 0 pixels.
- Left/right border: black.

First implementation:

- Use one scanline buffer of `[u16; 320]`.
- Fill 0..31 with black.
- Fill 32..287 with NES pixels.
- Fill 288..319 with black.
- Send one scanline or a small batch to LCD.

Avoid requiring a full 320x240 framebuffer for the first embedded milestone.
PSRAM can be used later if it simplifies double buffering.

## Controller Design

NES controller state:

```rust
pub struct ControllerState {
    pub a: bool,
    pub b: bool,
    pub select: bool,
    pub start: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}
```

NES serial read order:

1. A
2. B
3. Select
4. Start
5. Up
6. Down
7. Left
8. Right

CoreS3 button wiring assumption:

- GPIO input with pull-up.
- Pressed = low.
- Debounce in firmware, not in `nes-core`.
- Prevent impossible directions in firmware: if left and right are both pressed,
  report neither; same for up and down.

## CoreS3 Firmware Design

### Startup Flow

1. Initialize logging.
2. Initialize PSRAM support.
3. Initialize display and clear screen.
4. Initialize GPIO inputs for 8 buttons.
5. Initialize microSD.
6. Load first `.nes` file from `/roms`.
7. Create `Nes`.
8. Enter frame loop.

### Frame Loop

```text
loop:
  poll buttons
  set controller state
  run one NES frame
  push scanlines to LCD
  measure frame time
  optionally delay or frame-skip
```

Do not read ROM from SD during normal emulation. Load ROM into memory first.

### ROM Loading Policy

Initial:

- Load `/roms/game.nes`.
- Fail with a visible error screen if missing or unsupported.

Later:

- Add ROM selection menu.
- Cache parsed metadata.

## Error Handling

Use a single `NesError` enum in `nes-core`.

Initial variants:

- `InvalidInesHeader`
- `UnsupportedNes2`
- `UnsupportedTrainer`
- `UnsupportedMapper(u8)`
- `InvalidPrgSize`
- `InvalidChrSize`
- `IllegalOpcode { opcode: u8, pc: u16 }`

Firmware should render errors to the LCD and stop in a controlled loop.

## Testing Plan

### Unit Tests in `nes-core`

- iNES header parsing.
- NROM PRG mirroring.
- CHR ROM and CHR RAM behavior.
- CPU addressing modes.
- Status flag behavior.
- Controller serial read behavior.
- PPU palette mirroring.
- PPU nametable mirroring.

### Host Integration Tests

- Load a small Mapper 0 ROM.
- Run until first NMI.
- Dump frame to PPM.
- Compare stable output with a golden frame after renderer stabilizes.

### Embedded Smoke Tests

1. CoreS3 boot screen.
2. LCD color bars.
3. Button state viewer.
4. microSD file list.
5. ROM load and iNES metadata display.
6. CPU-only execution counter.
7. First rendered frame.

## First Coding Checklist

1. Create workspace and three crates.
2. Add `nes-core` error types and module skeleton.
3. Implement iNES parser.
4. Implement Mapper trait and NROM.
5. Implement controller shift register behavior.
6. Implement CPU registers, reset, memory bus reads/writes.
7. Implement a small subset of CPU opcodes needed by a minimal test ROM.
8. Add CPU opcode table and expand to official opcode set.
9. Implement PPU register read/write behavior.
10. Implement approximate background renderer.
11. Add host frame dump.
12. Add CoreS3 boot, LCD test, SD test.
13. Wire CoreS3 app to `nes-core`.

## Milestone Definition

### M0: Repository Ready

- Workspace builds.
- `nes-core` tests run on host.
- `cores3-app` has a compile target selected.

### M1: ROM Parsing and NROM

- Mapper 0 ROM parses.
- PRG/CHR reads pass tests.
- Unsupported mapper errors are clear.

### M2: CPU Core

- Official 6502 opcode set implemented enough for Mapper 0 games.
- Reset, NMI, IRQ, stack, branches, and page cycles are handled.

### M3: First Video

- Background and sprites render in host-runner.
- A frame can be dumped for inspection.

### M4: First CoreS3 Run

- Firmware loads `/roms/game.nes`.
- LCD displays NES video.
- 8 buttons control the game.
- Audio remains disabled.

### M5: Playability

- Frame pacing is stable.
- Common NROM games are playable.
- Basic performance metrics are visible in debug logs or overlay.

## Decisions to Revisit Later

- Whether to store full framebuffers in PSRAM.
- Whether to use `esp-idf-hal` or lower-level `esp-hal` for the final firmware.
- Whether to add APU before Mapper 1/2.
- Whether ROM selection belongs in firmware UI or host-side configuration.
- Whether to support save RAM and battery-backed files.
