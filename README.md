# Entropy Scanner

**Entropy Scanner** is a command-line tool written in Rust for analyzing file entropy in real-time. It provides detailed insights into the structure of file data by leveraging advanced algorithms such as Shannon entropy estimation, conflict-driven clause learning, and Bayesian inference. The tool also generates an ASCII art visualization of the file's entropy distribution, making data analysis both informative and visually engaging.

## Project Description
The Entropy Scanner aims to:

- Utilize **information-theoretic principles** to calculate the entropy of a file's contents.
- Implement **constraint satisfaction problem (CSP)** solving techniques for conflict resolution and analysis.
- Provide a user-friendly interface that displays results in real-time.
- Generate an easy-to-understand **ASCII art visualization** of the entropy distribution for quick insights into file data patterns.

The project demonstrates advanced algorithms, including:

- **Shannon Entropy Calculation**: Measure the randomness or unpredictability of data within a file.
- **Conflict-Driven Clause Learning (CDCL)**: A powerful approach used in solving CSPs and SAT problems.
- **Bayesian Inference**: Enhance confidence in entropy estimation by incorporating probabilistic reasoning.

This tool is useful for exploring data patterns in files, studying information security, and learning key concepts in entropy analysis and CSP solving.

---

## Features

### Real-time File Entropy Analysis
- Compute Shannon entropy of a file to evaluate its randomness.
- Analyze patterns and predict characteristics of the data.

### Constraint Satisfaction Problem Solving
- Use conflict-driven clause learning to resolve conflicts and improve analysis accuracy.

### ASCII Art Visualization
- Generate an ASCII-based histogram to represent the file entropy distribution.
- Visualize data entropy in an intuitive, graphical manner on the terminal.

---

## Installation

To build and use **Entropy Scanner**, you need to have Rust installed. If you do not already have Rust, you can install it from [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install).

Once Rust is installed, clone the repository and build the project using `cargo build`:

```sh
# Clone the repository
$ git clone https://github.com/yourusername/entropy-scanner.git
$ cd entropy-scanner

# Build the project
$ cargo build --release

# The executable will be available in the target/release directory
$ ./target/release/entropy-scanner <file_path>
```

---

## Usage Instructions

To use **Entropy Scanner**, follow these steps:

1. Open your terminal.
2. Navigate to the directory containing the compiled `entropy-scanner` binary.
3. Run the tool with the path to the file you want to analyze:

```sh
$ ./entropy-scanner path/to/your/file.txt
```

### Example

```sh
$ ./entropy-scanner example.txt

Output:
Entropy Scanner v1.0

Usage: entropy-scanner <file_path>

Analyzing file: example.txt

Entropy Analysis Result: 3.2578
Constraint Satisfaction Result: true

Entropy Visualization:
  32: ######################################## 0.1250
  97: #################### 0.0625
  98: ########## 0.0312
  99: ################ 0.0500

Overall Entropy: 3.2578
```

---

## Terminal Showcase

To view an animated demonstration of how the **Entropy Scanner** tool works, open the included `index.html` file in a web browser. The terminal-style showcase will simulate the output of the tool, including the entropy analysis and ASCII art visualization.

### Opening the Showcase

1. Navigate to the root directory of the project.
2. Open `index.html` in your preferred browser.
3. Watch the terminal animation display the tool's functionality in a visually appealing manner.

---

## How It Works

### Key Concepts

1. **Entropy Analysis**
   - The tool computes the Shannon entropy of the given file content.
   - Shannon entropy measures the level of disorder or unpredictability in a data source.
   
2. **Constraint Satisfaction Problem (CSP)**
   - Using a simplified **conflict-driven clause learning (CDCL)** algorithm, the tool detects and resolves conflicts in the data to improve the analysis.

3. **ASCII Art Visualization**
   - The entropy distribution is represented using a simple and readable histogram in the terminal.
   - Each character's occurrence frequency is plotted with a unique bar length, scaled to fit within a 40-character width.

---

## File Structure

```plaintext
entropy-scanner/
│
├── src/
│   ├── main.rs       # Entry point for the command-line tool.
│   ├── lib.rs        # Core library: entropy estimation and CSP solving.
│   └── utils.rs      # Utility functions: file I/O and ASCII art generator.
│
├── index.html        # Animated terminal showcase for demonstrating entropy scanner.
├── Cargo.toml        # Cargo dependency management file.
├── README.md         # Documentation and usage instructions.
```

---

## Key Functions

### Command-Line Tool (Rust)
- **`entropy_analysis`** (in `lib.rs`): Calculates the Shannon entropy of a file's content.
- **`constraint_satisfaction`** (in `lib.rs`): Uses conflict-driven clause learning to find and resolve conflicts in data.
- **`file_reader`** (in `utils.rs`): Reads the file content into memory.
- **`ascii_art_generator`** (in `utils.rs`): Generates a histogram as ASCII art to visualize file entropy.

### Terminal Showcase (HTML/JavaScript)
- **`typeWriter`** (in `index.html`): Simulates the tool's output in a terminal-like interface with a typewriter effect.

---

## Testing

Run the following command to execute the test suite:

```sh
$ cargo test
```

---

## License

This project is licensed under the [MIT License](LICENSE), meaning it is free for personal and commercial use.

---

## Contributions

Contributions are welcome! If you'd like to contribute to the project, please feel free to open an issue or submit a pull request on our [GitHub repository](https://github.com/yourusername/entropy-scanner).

---

## Author

Created by **Your Name**. For inquiries, feel free to reach out via [your.email@example.com](mailto:your.email@example.com).

Happy scanning!