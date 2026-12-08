use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait};

pub(super) fn list_inputs() -> Result<()> {
    let host = cpal::default_host();
    let mut devices = host.input_devices()?.peekable();
    if devices.peek().is_none() {
        println!("no input devices found");
        return Ok(());
    }

    for device in devices {
        println!("name: {device}");
        match device.id() {
            Ok(id) => println!("device id: {id}"),
            Err(e) => eprintln!("could not read the device id for {device}: {e}"),
        }
        match device.default_input_config() {
            Ok(cfg) => {
                println!(
                    "  default input: {} ch, {} Hz, {:?}",
                    cfg.channels(),
                    cfg.sample_rate(),
                    cfg.sample_format()
                );
            }
            Err(e) => eprintln!("could not read the default input config for {device}: {e}"),
        }
    }

    Ok(())
}
