use clap::Parser;
use fortuna::accumulator::Accumulator;
// use opencv::{
//     core::{Mat, MatTraitConstManual},
//     highgui::{self, wait_key},
//     videoio::{self, VideoCaptureTrait, VideoCaptureTraitConst},
// };
use std::error::Error;

/// The CLI for the Fortuna CSPRNG
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    name: String,

    /// Number of times to greet
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    // let mut cap = videoio::VideoCapture::new(0, videoio::CAP_ANY)?;
    //
    // if !cap.is_opened()? {
    //     panic!("Unable to open default camera!");
    // }
    //
    // let mut counter = 0;
    // let mut accumulator = Accumulator::new();
    //
    // let mut frame = Mat::default();
    // loop {
    //     if counter > 31 {
    //         counter = 0;
    //     }
    //
    //     cap.read(&mut frame)?;
    //
    //     highgui::imshow("frame", &frame)?;
    //
    //     let frame_bytes: &[u8] = frame.data_bytes()?;
    //     accumulator.add_event(0, counter, frame_bytes)?;
    //
    //     if wait_key(10 as i32)? == 27 {
    //         break;
    //     }
    //     counter += 1;
    // }
    //
    // highgui::destroy_all_windows()?;
    // cap.release()?;

    Ok(())
}
