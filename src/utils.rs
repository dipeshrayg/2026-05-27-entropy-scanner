// -*- coding: utf-8 -*-

use std::fs::File;
use std::io::{self, Read};
use std::error::Error;
use std::fmt;

/// Custom error type for ASCII art generation errors.
#[derive(Debug)]
struct AsciiArtError;

impl fmt::Display for AsciiArtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Failed to generate ASCII art")
    }
}

impl Error for AsciiArtError {}

/// Reads the entire content of a file into a String.
/// 
/// # Arguments
/// * `file_path` - The path to the file that needs to be read.
/// 
/// # Returns
/// A `Result` containing the file content as a `String` or an `io::Error`.
/// 
/// Example:
/// ```
/// let content = file_reader("example.txt").unwrap();
/// println!("File content: {}", content);
/// ```
pub fn file_reader(file_path: &str) -> Result<String, io::Error> {
    let mut file = File::open(file_path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}

/// Generates an ASCII art representation of the entropy of the given file content.
/// 
/// # Arguments
/// * `content` - A reference to a string containing the file's content.
/// * `entropy` - The calculated entropy value of the file's content.
/// 
/// # Returns
/// A `Result` containing the ASCII art representation as a `String` or an error.
/// 
/// Example:
/// ```
/// let ascii_art = ascii_art_generator("example content", 3.5).unwrap();
/// println!("ASCII Art:\n{}", ascii_art);
/// ```
pub fn ascii_art_generator(content: &str, entropy: f64) -> Result<String, Box<dyn Error>> {
    if content.is_empty() {
        return Err(Box::new(AsciiArtError));
    }

    let mut histogram = [0; 256];
    for &byte in content.as_bytes() {
        histogram[byte as usize] += 1;
    }

    let max_count = *histogram.iter().max().unwrap() as f64;

    let mut ascii_art = String::new();
    ascii_art.push_str("Entropy Visualization:\n");
    for (i, &count) in histogram.iter().enumerate() {
        if count > 0 {
            let bar_length = ((count as f64 / max_count) * 40.0).round() as usize; // Scale bar to fit within 40 characters.
            let bar = "#".repeat(bar_length);
            ascii_art.push_str(&format!("{:<3}: {:<40} {:.2}\n", i, bar, count as f64 / content.len() as f64));
        }
    }

    ascii_art.push_str(&format!("\nOverall Entropy: {:.4}\n", entropy));
    Ok(ascii_art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_reader_valid_file() {
        use std::io::Write;
        use std::fs::File;

        let test_file_path = "test_file.txt";
        let test_content = "hello world!";

        // Create a temporary test file.
        {
            let mut file = File::create(test_file_path).unwrap();
            writeln!(file, "{}", test_content).unwrap();
        }

        // Read the file and verify the content.
        let content = file_reader(test_file_path).unwrap();
        assert_eq!(content.trim(), test_content);

        // Clean up the test file.
        std::fs::remove_file(test_file_path).unwrap();
    }

    #[test]
    fn test_file_reader_invalid_file() {
        let result = file_reader("non_existent_file.txt");
        assert!(result.is_err());
    }

    #[test]
    fn test_ascii_art_generator() {
        let content = "aaaaabbbbcccdde";
        let entropy = 2.5;
        let ascii_art = ascii_art_generator(content, entropy).unwrap();
        assert!(ascii_art.contains("Entropy Visualization"));
        assert!(ascii_art.contains("Overall Entropy: 2.5000"));
    }

    #[test]
    fn test_ascii_art_generator_empty_content() {
        let content = "";
        let entropy = 0.0;
        let result = ascii_art_generator(content, entropy);
        assert!(result.is_err());
    }
}