use std::process::ExitCode;

use bloody_a70::{BloodyA70, Color, LiveEffect};
use hp_omen_gpu_rgb::{Controller, Rgb as GpuRgb};
use omen_rgb::{OuterLed, OuterLight, OuterPower, Rgb};

const USAGE: &str = "\
lighting-toggle - turn all computer lighting off or on white

USAGE:
  lighting-toggle <off|on>

COMMANDS:
  off    Turn case, GPU and mouse lighting off
  on     Turn case, GPU and mouse lighting on white";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let action = match (
        args.next(),
        args.next(),
    ) {
        (Some(arg), None) => arg,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let on = match action.as_str() {
        "off" => false,
        "on" => true,
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        "-V" | "--version" => {
            println!(
                "lighting-toggle {}",
                env!("CARGO_PKG_VERSION")
            );
            return ExitCode::SUCCESS;
        }
        other => {
            eprintln!("lighting-toggle: unknown command: {other}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let mut ok = true;
    ok &= report(
        "outer",
        outer(on),
    );
    ok &= report(
        "gpu",
        gpu(on),
    );
    ok &= report(
        "mouse",
        mouse(on),
    );
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn report(component: &str, result: Result<(), String>) -> bool {
    match result {
        Ok(()) => true,
        Err(err) => {
            eprintln!("lighting-toggle: {component}: {err}");
            false
        }
    }
}

fn outer(on: bool) -> Result<(), String> {
    let mut outer = OuterLight::open().map_err(|err| err.to_string())?;
    let mut errors = Vec::new();
    for led in OuterLed::NAMED {
        let result = if on {
            outer.set_static(
                led,
                OuterPower::On,
                Rgb::WHITE,
            )
        } else {
            outer.set_off(
                led,
                OuterPower::On,
            )
        };
        if let Err(err) = result {
            errors.push(
                format!(
                    "LED {}: {err}",
                    led.id()
                ),
            );
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}

fn gpu(on: bool) -> Result<(), String> {
    let gpu = Controller::open().map_err(|err| err.to_string())?;
    if on {
        gpu.set_static(
            GpuRgb::WHITE,
            255,
        )
    } else {
        gpu.off()
    }
    .map_err(|err| err.to_string())
}

fn mouse(on: bool) -> Result<(), String> {
    let mouse = BloodyA70::open().map_err(|err| format!("{err:#}"))?;
    let mut errors = Vec::new();
    if on {
        if let Err(err) = mouse.on() {
            errors.push(format!("brightness: {err:#}"));
        }
        if let Err(err) = mouse.set_color(
            Color {
                red: 0xff,
                green: 0xff,
                blue: 0xff,
            },
            LiveEffect::Constant,
        ) {
            errors.push(format!("color: {err:#}"));
        }
    } else if let Err(err) = mouse.off() {
        errors.push(format!("{err:#}"));
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}
