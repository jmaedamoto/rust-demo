use std::{env, fs, process::ExitCode};

use nes_core::{FRAME_HEIGHT, FRAME_WIDTH, InesRom, Nes, Nrom, VideoSink};

fn main() -> ExitCode {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "host-runner".to_owned());
    let Some(path) = args.next() else {
        eprintln!("usage: {program} <rom.nes> [cpu-steps] [--dump-frame <out.ppm>]");
        return ExitCode::from(2);
    };
    let mut steps = None;
    let mut frame_path = None;

    while let Some(value) = args.next() {
        if value == "--dump-frame" {
            let Some(out) = args.next() else {
                eprintln!("error: --dump-frame requires an output path");
                return ExitCode::from(2);
            };
            frame_path = Some(out);
        } else if steps.is_none() {
            match value.parse::<usize>() {
                Ok(parsed) => steps = Some(parsed),
                Err(err) => {
                    eprintln!("error: invalid cpu-steps value {value:?}: {err}");
                    return ExitCode::from(2);
                }
            }
        } else {
            eprintln!("error: unexpected argument {value:?}");
            return ExitCode::from(2);
        }
    }

    match run(&path, steps, frame_path.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(path: &str, steps: Option<usize>, frame_path: Option<&str>) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|err| format!("failed to read {path}: {err}"))?;
    let rom = InesRom::parse(&bytes).map_err(|err| format!("failed to parse ROM: {err}"))?;
    let prg_kib = rom.prg_rom.len() / 1024;
    let chr_kib = rom.chr_rom.len() / 1024;
    let has_chr_ram = rom.has_chr_ram;
    let mirroring = rom.mirroring;

    Nrom::new(rom).map_err(|err| format!("failed to create NROM mapper: {err}"))?;

    println!("ROM loaded: {path}");
    println!("mapper: 0 / NROM");
    println!("PRG ROM: {prg_kib} KiB");
    if has_chr_ram {
        println!("CHR RAM: {chr_kib} KiB");
    } else {
        println!("CHR ROM: {chr_kib} KiB");
    }
    println!("mirroring: {mirroring:?}");

    if let Some(steps) = steps {
        let mut nes =
            Nes::from_ines(&bytes).map_err(|err| format!("failed to initialize NES: {err}"))?;
        let mut cycles = 0_u64;
        for step in 0..steps {
            match nes.step_cpu() {
                Ok(step_cycles) => cycles += u64::from(step_cycles),
                Err(err) => {
                    return Err(format!(
                        "CPU stopped at step {step}, pc={:#06x}: {err}",
                        nes.cpu.pc
                    ));
                }
            }
        }
        println!("CPU steps: {steps}");
        println!("CPU cycles: {cycles}");
        println!("CPU PC: {:#06x}", nes.cpu.pc);
    }

    if let Some(frame_path) = frame_path {
        let mut nes =
            Nes::from_ines(&bytes).map_err(|err| format!("failed to initialize NES: {err}"))?;
        let mut frame = PpmFrame::default();
        let info = nes
            .run_frame(&mut frame)
            .map_err(|err| format!("failed to render frame: {err}"))?;
        fs::write(frame_path, frame.to_ppm())
            .map_err(|err| format!("failed to write {frame_path}: {err}"))?;
        println!(
            "dumped frame {} to {frame_path} ({} CPU cycles)",
            info.frame_number, info.cpu_cycles
        );
    }

    Ok(())
}

struct PpmFrame {
    pixels: Vec<u16>,
}

impl Default for PpmFrame {
    fn default() -> Self {
        Self {
            pixels: vec![0; FRAME_WIDTH * FRAME_HEIGHT],
        }
    }
}

impl PpmFrame {
    fn to_ppm(&self) -> Vec<u8> {
        let mut bytes = format!("P6\n{} {}\n255\n", FRAME_WIDTH, FRAME_HEIGHT).into_bytes();
        for &rgb565 in &self.pixels {
            let r5 = ((rgb565 >> 11) & 0x1f) as u8;
            let g6 = ((rgb565 >> 5) & 0x3f) as u8;
            let b5 = (rgb565 & 0x1f) as u8;
            bytes.push((r5 << 3) | (r5 >> 2));
            bytes.push((g6 << 2) | (g6 >> 4));
            bytes.push((b5 << 3) | (b5 >> 2));
        }
        bytes
    }
}

impl VideoSink for PpmFrame {
    fn begin_frame(&mut self) {
        self.pixels.fill(0);
    }

    fn push_scanline(&mut self, y: u16, pixels: &[u16; FRAME_WIDTH]) {
        let start = usize::from(y) * FRAME_WIDTH;
        self.pixels[start..start + FRAME_WIDTH].copy_from_slice(pixels);
    }

    fn end_frame(&mut self) {}
}
