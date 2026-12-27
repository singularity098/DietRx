//! Prints DietRx's analysis of meals given on the command line, for every
//! condition: `cargo run -p dietrx --example explore -- "pho" "2 eggs"`.

use dietrx::analyze::analyze_text;
use dietrx::conditions;
use dietrx::model::{ChosenCondition, Strictness};

fn main() {
    let chosen: Vec<ChosenCondition> =
        conditions::all().iter().map(|c| ChosenCondition { id: c.id.into(), strictness: Strictness::Standard }).collect();
    for text in std::env::args().skip(1) {
        let a = analyze_text(&text, &chosen);
        println!("\n=== {text}  →  {}", a.title);
        for it in &a.items {
            println!("    {} = {} [{}]", it.phrase, it.food, it.amount);
        }
        if !a.unrecognized.is_empty() {
            println!("    unrecognized: {:?}", a.unrecognized);
        }
        let line: Vec<String> = a.scores.iter().map(|s| format!("{}={}", s.id, s.score)).collect();
        println!("  {}", line.join(" "));
        for s in a.scores.iter().filter(|s| s.score >= 4) {
            let r: Vec<String> = s.reasons.iter().take(3).map(|r| format!("{} [{}] {:+.1}", r.text, r.detail, if r.benefit { -r.points } else { r.points })).collect();
            println!("    {} {}: {}", s.name, s.score, r.join("; "));
        }
        for d in &a.dose_notes { println!("  • {d}"); }
        for t in &a.tradeoffs { println!("  ⇄ {t}"); }
        for m in &a.motility { println!("  ~ {:?} gut: {} [{}] {:.2}", m.direction, m.label, m.detail, m.strength); }
        for h in &a.hidden { println!("  ! {}: {}", h.ingredient, h.explanation.chars().take(70).collect::<String>()); }
    }
}
