use std::env;
use std::path::PathBuf;
use std::process::exit;

const COMMAND_NAME: &str = "ls";
const CURRENT_DIR: &str = ".";

fn main() {
    // Handle the command line arguments
    // Skip the command itself
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() > 1 {
        eprintln!("Only ");
        exit(1);
    }
    let path_arg: Option<&String> = args.first();
    let path: String;
    match path_arg {
        Some(p) => path = p.to_string(),
        None => path = String::from(CURRENT_DIR),
    }
    //let opts: Vec<String> = args
    // for el in args {
    //     print!("{el}");
    // }

    let dir = PathBuf::from(path);
    validate_path(&dir);

    println!("selected dir: {}", dir.display());

    for el in dir.read_dir().expect("Error: not a directory") {
        if let Ok(file) = el {
            print!("{} ", file.file_name().display());
        }
    }
}

/// Validates the existence of a path string
fn validate_path(path: &PathBuf) {
    if !path.exists() {
        eprintln!(
            "{}: cannot access '{}': No such file or directory",
            COMMAND_NAME,
            path.display()
        );
        exit(2);
    }
}
