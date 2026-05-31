use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::sync::mpsc;
use std::{thread, time::Duration};

use hand::Hand;
use hand_signs::{HandSign, MIDDLE_BENT, PEACE_SIGN, ROCK_SIGN};
use piper_rs::Piper;
use rodio::{OutputStream, Sink, buffer::SamplesBuffer};

// Create a separate thread to process text-to-speech,
// and use the main thread to detect and process hand movements
fn main() -> Result<(), Box<dyn Error>> {
    println!("Starting sensor readings (Press Ctrl+C to quit)...");

    let config_path = Path::new("./model/voice.onnx.json");
    let onnx_path = Path::new("./model/voice.onnx");

    println!("Initializing Piper TTS...");
    let mut piper = Piper::new(onnx_path, config_path).expect("Failed to initialize Piper model)");
    println!("Model loaded successfully!");

    let (tx, rx) = mpsc::channel::<String>();

    // Text-to-speech thread
    thread::spawn(move || {
        // Get the default device audio output stream
        let (_stream, handle) = match OutputStream::try_default() {
            Ok(v) => {
                println!("tts: audio device opened");
                v
            }
            Err(e) => {
                eprintln!("tts: failed to open audio device: {}", e);
                return;
            }
        };
        // Create a handle to the default audio output
        let sink = match Sink::try_new(&handle) {
            Ok(s) => {
                println!("tts: sink created");
                s
            }
            Err(e) => {
                eprintln!("tts: failed to create sink: {}", e);
                return;
            }
        };

        // Constantly process incoming words
        for word in rx {
            println!("tts: received word: '{}'", word);

            match piper.create(&word, false, None, None, None, None) {
                Ok((samples, sample_rate)) => {
                    println!(
                        "tts: synthesized {} samples at {}Hz",
                        samples.len(),
                        sample_rate
                    );
                    let buffer = SamplesBuffer::new(1, sample_rate, samples);
                    sink.append(buffer);
                    sink.sleep_until_end();
                    println!("tts: playback finished");
                }
                Err(e) => eprintln!("tts: synthesis error: {:?}", e),
            }
        }
    });

    let mut word_to_sign: HashMap<String, HandSign> = HashMap::new();

    word_to_sign.insert("hello how are you".to_string(), PEACE_SIGN);
    word_to_sign.insert("where is the bathroom".to_string(), ROCK_SIGN);
    word_to_sign.insert("i need assistance".to_string(), MIDDLE_BENT);

    let mut hand = Hand::new(word_to_sign);

    loop {
        thread::sleep(Duration::from_millis(40));

        if let Some(word) = hand.update() {
            println!("main: detected word: '{}'", word);
            if let Err(e) = tx.send(word) {
                eprintln!("main: channel send failed: {}", e);
            }
        }
    }
}
