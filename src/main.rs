use std::env;
use std::fs::File;
use std::io::{self, BufReader, Read};

/// Holds the core metrics we are counting
struct Counts {
    lines: usize,
    words: usize,
    bytes: usize,
}

/// Reads from any source implementing `Read` and calculates counts
fn count_input<R: Read>(mut reader: R) -> io::Result<Counts> {
    let mut buffer = [0; 8192]; // 8KB buffer for efficient chunk reading
    let mut lines = 0;
    let mut words = 0;
    let mut bytes = 0;
    let mut in_word = false;

    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break; // End of file/input reached
        }
        bytes += n;

        // Iterate through the buffer to count lines and words
        for &byte in &buffer[..n] {
            if byte == b'\n' {
                lines += 1;
            }
            
            if byte.is_ascii_whitespace() {
                in_word = false;
            } else if !in_word {
                in_word = true;
                words += 1;
            }
        }
    }

    Ok(Counts { lines, words, bytes })
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // If arguments are provided, treat them as file paths
    if args.len() > 1 {
        let mut total_lines = 0;
        let mut total_words = 0;
        let mut total_bytes = 0;

        for filename in &args[1..] {
            match File::open(filename) {
                Ok(file) => {
                    let reader = BufReader::new(file);
                    match count_input(reader) {
                        Ok(counts) => {
                            println!("{:7} {:7} {:7} {}", counts.lines, counts.words, counts.bytes, filename);
                            total_lines += counts.lines;
                            total_words += counts.words;
                            total_bytes += counts.bytes;
                        }
                        Err(e) => eprintln!("wc: {}: {}", filename, e),
                    }
                }
                Err(e) => eprintln!("wc: {}: {}", filename, e),
            }
        }

        // Print totals if more than one file was processed
        if args.len() > 2 {
            println!("{:7} {:7} {:7} total", total_lines, total_words, total_bytes);
        }
    } else {
        // No arguments provided, read from standard input
        let stdin = io::stdin();
        let reader = stdin.lock(); // Lock stdin for better performance
        match count_input(reader) {
            Ok(counts) => println!("{:7} {:7} {:7}", counts.lines, counts.words, counts.bytes),
            Err(e) => eprintln!("wc: {}", e),
        }
    }
}