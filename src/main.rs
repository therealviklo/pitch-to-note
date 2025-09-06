use std::env;
use std::io::{self, Write};

type Float = f64;

const NOTES: [&str; 12] = [
    "A",
    "A♯",
    "B",
    "C",
    "C♯",
    "D",
    "D♯",
    "E",
    "F",
    "F♯",
    "G",
    "G♯",
];

fn main() -> Result<(), String> {
    let pitch = {
        let mut args = env::args();
        if args.len() > 2 {
            return Err("Cannot handle more than one command line argument".into())
        } else if let Some(pitch) = args.nth(1) {
            pitch.parse::<Float>()
                .map_err(|_| "Pitch is not a valid number")?
        } else {
            print!("Enter a pitch: ");
            io::stdout().flush()
                .map_err(|e| e.to_string())?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)
                .map_err(|e| e.to_string())?;
            input.trim().parse::<Float>()
                .map_err(|_| "Pitch is not a valid number")?
        }
    };
    let note_num = (Float::ln(pitch) - Float::ln(440.0)) / Float::ln(Float::exp2(1.0 / 12.0));
    let note_num_rounded = Float::round(note_num) as isize;
    let note_index = note_num_rounded.rem_euclid(12) as usize;
    let octave = (note_num_rounded + 9).div_euclid(12) + 4;
    let note_name = NOTES[note_index];
    let nearest_tone_pitch = 440.0 * Float::exp2(note_num_rounded as Float / 12.0);
    println!("Nearest note: {}{} ({:.2} Hz)", note_name, octave, nearest_tone_pitch);
    println!("Actual offset from A4: {:.2}", note_num);
    Ok(())
}