use anyhow::{Result, bail};
use cpal::{
    Stream,
    traits::{DeviceTrait, HostTrait},
};

pub(crate) fn list_inputs() -> Result<()> {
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

pub(crate) fn listen(device_id: Option<&str>, channel: u16) -> Result<Stream> {
    let host = cpal::default_host();

    let device = match device_id {
        Some(d) => {
            let id = d.parse::<cpal::DeviceId>()?;
            host.device_by_id(&id)
        }
        None => host.default_input_device(),
    };

    let device = match device {
        Some(d) => d,
        None => {
            bail!("could not read the device");
        }
    };

    let cfg = device.default_input_config()?;
    let channel_count = cfg.channels();
    if !(1..=channel_count).contains(&channel) {
        bail!("channel {channel} is invalid; choose a channel from 1 to {channel_count}");
    }

    let stream = device.build_input_stream(
        cfg.into(),
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let peak = data.iter().fold(0.0_f32, |max, &s| max.max(s.abs()));
            println!("{} samples | peak amplitude: {:.4}", data.len(), peak);
        },
        |err| eprint!("error occurred: {}", err),
        None,
    )?;

    Ok(stream)
}
