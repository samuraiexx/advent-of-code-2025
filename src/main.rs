use std::env;
use std::process::Stdio;

use dialoguer::{Confirm, Select, theme::ColorfulTheme};

fn main() {
    let days: Vec<String> = (1..=12).map(|day| format!("Day {}", day)).collect();

    let day_selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Pick the day")
        .items(&days[..])
        .interact()
        .unwrap();

    let day_selected = day_selection + 1;

    let version_selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Pick which version")
        .items(&["Base", "Gold star"])
        .interact()
        .unwrap();

    let start_selected = version_selection == 1;

    // Execute ./dayX or ./dayX_ with input from input/dayX
    let bin_name = if start_selected {
        format!("day{}_", day_selected)
    } else {
        format!("day{}", day_selected)
    };

    let exe = env::current_exe().unwrap();
    let path = exe.parent().unwrap();
    let file = std::fs::File::open(path.join(format!("input/day{}-test", day_selected)))
        .expect("Unable to open input file");

    let target_bin = path.join(bin_name);

    let status = std::process::Command::new(&target_bin)
        .stdin(Stdio::from(file))
        .status()
        .expect("failed to execute process");

    println!("\nProcess exited with: {}", status);

    let run_non_test = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Run non-test input?")
        .interact()
        .unwrap();

    if !run_non_test {
        return;
    }

    let file = std::fs::File::open(path.join(format!("input/day{}", day_selected)))
        .expect("Unable to open input file");
    let status = std::process::Command::new(&target_bin)
        .stdin(Stdio::from(file))
        .status()
        .expect("failed to execute process");

    println!("\nProcess exited with: {}", status);
}
