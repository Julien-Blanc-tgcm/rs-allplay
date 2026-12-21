// SPDX-License-Identifier: BSL-1.0
//! Envoie une commande `net.allplay.MediaPlayer` à un lecteur.
//!
//! ```sh
//! cargo run -p allplay-media --example player_cmd -- 127.0.0.1:9955 :1.42 resume
//! ```

use std::error::Error;

use allplay_media::alljoyn::BusAttachment;
use allplay_media::{MediaPlayerClient, VolumeClient, ZoneManagerClient};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let router = args.next().unwrap_or_else(|| "127.0.0.1:9955".to_owned());
    let destination = args.next().expect("destination AllJoyn requise");
    let command = args.next().unwrap_or_else(|| "resume".to_owned());
    let command_args: Vec<String> = args.collect();

    let bus = BusAttachment::new();
    bus.connect_tcp(router.as_str()).await?;
    let session = bus.join_session(destination.as_str(), 1).await?;
    let client = MediaPlayerClient::for_service(&bus, destination.clone()).with_session_id(session);
    let volume = VolumeClient::for_service(&bus, destination.clone()).with_session_id(session);

    match command.as_str() {
        "resume" => {
            client.resume().await?;
            println!("Resume : ok");
        }
        "play" => {
            client.play(0, 0, false).await?;
            println!("Play : ok");
        }
        "pause" => {
            client.pause().await?;
            println!("Pause : ok");
        }
        "stop" => {
            client.stop().await?;
            println!("Stop : ok");
        }
        "state" => {
            println!("{:?}", client.play_state().await?);
        }
        "watch" => {
            let seconds: f64 = command_args
                .first()
                .map(String::as_str)
                .unwrap_or("10")
                .parse()?;
            let interval_ms: u64 = command_args
                .get(1)
                .map(String::as_str)
                .unwrap_or("100")
                .parse()?;
            let start = std::time::Instant::now();
            let deadline = start + std::time::Duration::from_secs_f64(seconds);
            let interval = std::time::Duration::from_millis(interval_ms.max(10));
            let mut last: Option<String> = None;
            loop {
                match client.play_state().await {
                    Ok(state) => {
                        let text = format!("{state:?}");
                        if last.as_deref() != Some(text.as_str()) {
                            println!("{:8.3}s {text}", start.elapsed().as_secs_f64());
                            last = Some(text);
                        }
                    }
                    Err(error) => {
                        println!("{:8.3}s erreur {error}", start.elapsed().as_secs_f64());
                    }
                }
                if std::time::Instant::now() >= deadline {
                    break;
                }
                tokio::time::sleep(interval).await;
            }
        }
        "info" => {
            println!("{:?}", client.get_player_info().await?);
        }
        "playlist" => {
            println!("{:?}", client.get_playlist().await?);
        }
        "volume" => {
            println!(
                "Volume : {} (mute: {}, enabled: {})",
                volume.volume().await?,
                volume.mute().await?,
                volume.enabled().await?
            );
        }
        "set-volume" => {
            let value = command_args
                .first()
                .ok_or("valeur de volume requise")?
                .parse::<i16>()?;
            volume.set_volume(value).await?;
            println!("Volume réglé à {value}");
        }
        "mute" => {
            volume.set_mute(true).await?;
            println!("Mute : ok");
        }
        "unmute" => {
            volume.set_mute(false).await?;
            println!("Unmute : ok");
        }
        "release" => {
            let zone = ZoneManagerClient::for_service(&bus, destination).with_session_id(session);
            println!("{:?}", zone.create_zone(Vec::new()).await?);
        }
        "create" => {
            let zone = ZoneManagerClient::for_service(&bus, destination).with_session_id(session);
            println!("{:?}", zone.create_zone(command_args).await?);
        }
        other => {
            eprintln!("commande inconnue : {other}");
            std::process::exit(2);
        }
    }

    let _ = bus.leave_session(session).await;
    bus.disconnect().await;
    Ok(())
}
