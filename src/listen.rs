use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub(super) fn list_inputs() -> Result<()> {
    let host = cpal::default_host();
    for device in host.input_devices()? {
        let cfg = device.default_input_config()?;
        println!("#########");
        println!("name: {device}");
        println!("device id: {:?}", device.id()?);
        println!("channels: {:?}", cfg.channels());
        println!("sample rate: {:?}", cfg.sample_rate());
        println!("sample format: {:?}", cfg.sample_format());
        println!("#########");

        let stream = device.build_input_stream(
            cfg.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let peak = data.iter().fold(0.0_f32, |max, &s| max.max(s.abs()));
                println!("{} samples | peak amplitude: {:.4}", data.len(), peak);
            },
            |err| eprint!("error occurred: {}", err),
            None,
        )?;
        stream.play()?;
    }

    Ok(())
}
