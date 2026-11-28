//! Prints how DietRx reads and ranks a restaurant menu, from text files (one
//! per page; blank lines separate blocks), for the conditions given:
//! `cargo run -p dietrx --example menu -- page1.txt page2.txt -c gluten_free,low_fodmap`.

use dietrx::conditions;
use dietrx::menu::{analyze_menu, Coverage};
use dietrx::model::{ChosenCondition, Strictness};

fn main() {
    let mut pages = Vec::new();
    let mut ids: Option<Vec<String>> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "-c" {
            ids = args.next().map(|s| s.split(',').map(str::to_string).collect());
        } else {
            pages.push(std::fs::read_to_string(&a).unwrap_or_else(|e| panic!("{a}: {e}")));
        }
    }
    let chosen: Vec<ChosenCondition> = match ids {
        Some(ids) => ids.into_iter().map(|id| ChosenCondition { id, strictness: Strictness::Standard }).collect(),
        None => conditions::all().iter().map(|c| ChosenCondition { id: c.id.into(), strictness: Strictness::Standard }).collect(),
    };
    let m = analyze_menu(&pages, &chosen);
    println!("{} dishes ({} lines skipped)\n", m.items.len(), m.skipped_lines);
    for it in &m.items {
        let cov = match it.coverage {
            Coverage::Full => "",
            Coverage::Partial => " (partly recognised)",
            Coverage::None => " (not recognised)",
        };
        println!("{:>2}  {}{}  [{}] {}", it.overall, it.name, cov, it.price, it.marks.join(" "));
        if !it.description.is_empty() {
            println!("      {}", it.description);
        }
        println!("      = {}", it.meal_text);
        let flags: Vec<String> = it.flagged.iter().take(4).map(|c| format!("{} {}", c.name, c.score)).collect();
        if !flags.is_empty() {
            println!("      ! {}", flags.join(", "));
        }
        if !it.unrecognized.is_empty() {
            println!("      ? {:?}", it.unrecognized);
        }
    }
}
