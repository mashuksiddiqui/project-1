use notify::{Config, RecommendedWatcher, RecursiveMode, Result, Watcher, Event};
use std::process::Command;
use std::sync::mpsc::channel;
use std::env;
use std::time::Duration;

fn run_command(cmd: &str) {
    println!("> Running: {}", cmd);
    let status = if cfg!(target_os = "windows") {
        Command::new("cmd").args(&["/C", cmd]).status()
    } else {
        Command::new("sh").args(&["-c", cmd]).status()
    };

    match status {
        Ok(s) if s.success() => println!("✔ Command completed successfully"),
        Ok(s) => eprintln!("✘ Command exited with status: {:?}", s.code()),
        Err(e) => eprintln!("✘ Failed to run command: {}", e),
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <path> <command>", args[0]);
        std::process::exit(1);
    }
    let path = &args[1];
    let command = &args[2];

    let (tx, rx) = channel();

    let mut watcher: RecommendedWatcher = Watcher::new(tx, Config::default())?;
    watcher.watch(path.as_ref(), RecursiveMode::Recursive)?;

    println!("👀 Watching `{}` for changes...", path);
    run_command(command);

    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(Ok(Event{..})) => {
                println!("🔄 Change detected, re-running command...");
                run_command(command);
            }
            Ok(Err(e)) => eprintln!("watch error: {:?}", e),
            Err(_) => {} // timeout, continue loop
        }
    }
}
