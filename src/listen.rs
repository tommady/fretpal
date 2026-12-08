use anyhow::{Result, bail};
use cpal::{
    Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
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

pub(crate) fn listen(device_id: &str, channel: u16) -> Result<Stream> {
    let host = cpal::default_host();
    let device = match host.device_by_id(&cpal::DeviceId::new(host.id(), device_id)) {
        Some(d) => d,
        None => {
            bail!("could not read the given device by {device_id}");
        }
    };
    let cfg = device.default_input_config()?;
    if cfg.channels() != channel {
        bail!("the supported channel is not match the input one {channel}");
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
