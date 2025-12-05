use std::{
    fs::read_to_string,
    process::exit,
    time::Instant
};

mod problems;

fn main() {
    let start_time = Instant::now();

    let args: Vec<String> = std::env::args().collect();

    let problem_selected: String = args.get(1).cloned().unwrap_or_else(|| {
        eprintln!("Error: Problem Number is Required!");
        exit(1);
    });

    let optimized: bool = args.iter().any(|arg| arg == "--optimized" || arg == "-o");

    let file_parse_start_time = Instant::now();
    let file_path = format!("inputs/{problem_selected}.txt");
    let input = read_to_string(file_path).unwrap_or_else(|_| {
        eprintln!("Error: File does not exist inputs/{problem_selected:?}.txt");
        exit(1);
    });
    let file_parse_duration = file_parse_start_time.elapsed();
    println!("Time to parse input: {file_parse_duration:?}");

    match problem_selected.as_str() {
        "5" => problems::day5::main(&input, optimized),
        _ => {
            eprintln!("Error: {problem_selected} is not yet implemented");
            exit(1);
        }
    };

    let total_duration = start_time.elapsed();
    println!("Total Elapsed Time: {total_duration:?}");
}
