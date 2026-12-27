//! Restaurant menus: the text read from photos of a menu's pages, split into
//! its dishes (name, description, price), each one scored for the chosen
//! conditions, and the list ordered from least to most concern.
//!
//! A menu describes a dish rather than listing what's on the plate, so the
//! description isn't added on top of the dish: "Chicken tikka masala:
//! chicken in a creamy tomato sauce with garlic" is one curry, not a curry
//! plus chicken plus tomato sauce plus garlic. What the description adds
//! that the dish's recipe doesn't have (bacon on a burger, aioli on the
//! side) counts as a side portion. A dish DietRx doesn't know is scored
//! from what its description says it's made of.

use std::collections::{BTreeSet, HashSet};

use crate::analyze::{self, Item};
use crate::kb::{self, Kb};
use crate::model::*;
use crate::ScoreChip;

// ------------------------------------------------------------------ records

/// A line of text read from a photo, with where it was on the page (in
/// pixels) and the block of text it belonged to.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct OcrLine {
    pub text: String,
    pub block: u32,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Coverage {
    /// Everything that matters in the name and description was recognised.
    Full,
    /// Some words weren't recognised: the score may miss something.
    Partial,
    /// Nothing was recognised: no score.
    None,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MenuItem {
    pub name: String,
    pub description: String,
    /// As printed ("14", "$12.50", "MP"), or empty.
    pub price: String,
    /// Which photo it was on, from 0.
    pub page: u32,
    /// Its place on the menu, from 0 (the list is sorted by score).
    pub position: u32,
    /// The worst score for the chosen conditions (1 when nothing was recognised).
    pub overall: u8,
    pub level: Level,
    /// The conditions scoring 4 or more, worst first.
    pub flagged: Vec<ScoreChip>,
    pub coverage: Coverage,
    /// Words that weren't recognised (and aren't just menu talk).
    pub unrecognized: Vec<String>,
    /// Diet marks printed beside it: "V", "GF"…
    pub marks: Vec<String>,
    /// What the menu says about its whole section, counted with it.
    pub context: String,
    pub analysis: MealAnalysis,
    /// The dish as meal text DietRx reads back the same way ("300 g indian
    /// curry, 9 g basil"), for logging it.
    pub meal_text: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MenuAnalysis {
    /// Least concern first; items nothing was recognised in come last.
    pub items: Vec<MenuItem>,
    /// How many lines were left out as headings, prices, add-ons and small print.
    pub skipped_lines: u32,
}

// ------------------------------------------------------------------ page layout

fn is_price_only(s: &str) -> bool {
    let t = s.trim();
    !t.is_empty() && t.chars().any(|c| c.is_ascii_digit()) && clean_line(t).text.is_empty() && !clean_line(t).price.is_empty()
}

fn overlap(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.1.min(b.1) - a.0.max(b.0)).max(0)
}

/// A page's text in reading order, from the lines a photo was read as:
/// prices printed in a column of their own go back on their dish's line,
/// two-column menus are read a column at a time, and blocks of text are
/// separated by blank lines.
pub fn page_text(lines: &[OcrLine]) -> String {
    let mut lines: Vec<OcrLine> = lines.iter().filter(|l| !l.text.trim().is_empty()).cloned().collect();
    if lines.is_empty() {
        return String::new();
    }
    // Prices on their own: onto the nearest line to their left on the same row.
    let mut gone = vec![false; lines.len()];
    for i in 0..lines.len() {
        if !is_price_only(&lines[i].text) {
            continue;
        }
        let row = (lines[i].top, lines[i].bottom);
        let h = (row.1 - row.0).max(1);
        let best = (0..lines.len())
            .filter(|&j| j != i && !gone[j] && !is_price_only(&lines[j].text) && lines[j].right <= lines[i].left + h)
            .filter(|&j| {
                let o = overlap(row, (lines[j].top, lines[j].bottom));
                o * 2 >= h.min((lines[j].bottom - lines[j].top).max(1))
            })
            .max_by_key(|&j| lines[j].right);
        if let Some(j) = best {
            let p = lines[i].text.trim().to_string();
            lines[j].text = format!("{} {}", lines[j].text.trim_end(), p);
            gone[i] = true;
        }
    }
    let lines: Vec<OcrLine> = lines.into_iter().zip(gone).filter(|(_, g)| !g).map(|(l, _)| l).collect();

    // Blocks, with their boxes.
    let mut ids: Vec<u32> = lines.iter().map(|l| l.block).collect();
    ids.sort();
    ids.dedup();
    struct Block {
        lines: Vec<OcrLine>,
        left: i32,
        top: i32,
        right: i32,
    }
    let mut blocks: Vec<Block> = ids
        .iter()
        .map(|id| {
            let mut ls: Vec<OcrLine> = lines.iter().filter(|l| l.block == *id).cloned().collect();
            ls.sort_by_key(|l| (l.top, l.left));
            Block {
                left: ls.iter().map(|l| l.left).min().unwrap_or(0),
                top: ls.iter().map(|l| l.top).min().unwrap_or(0),
                right: ls.iter().map(|l| l.right).max().unwrap_or(0),
                lines: ls,
            }
        })
        .collect();
    let x0 = blocks.iter().map(|b| b.left).min().unwrap_or(0);
    let x1 = blocks.iter().map(|b| b.right).max().unwrap_or(1);
    let w = (x1 - x0).max(1);
    let wide = |b: &Block| (b.right - b.left) * 100 > w * 55;

    // Two columns when a gap down the middle third crosses no narrow block.
    let narrow: Vec<&Block> = blocks.iter().filter(|b| !wide(b)).collect();
    let mut gutter: Option<i32> = None;
    if narrow.len() >= 4 {
        let mut best: Option<(usize, i32)> = None;
        for k in 30..=70 {
            let x = x0 + w * k / 100;
            let crossing = narrow.iter().filter(|b| b.left < x && b.right > x).count();
            let left = narrow.iter().filter(|b| b.right <= x).count();
            let right = narrow.iter().filter(|b| b.left >= x).count();
            if crossing == 0 && left >= 2 && right >= 2 && best.is_none_or(|(c, _)| c > crossing) {
                best = Some((crossing, x));
            }
        }
        gutter = best.map(|b| b.1);
    }

    blocks.sort_by_key(|b| (b.top, b.left));
    let mut order: Vec<usize> = Vec::new();
    match gutter {
        None => order.extend(0..blocks.len()),
        Some(g) => {
            // Wide blocks (titles across the page) separate bands; each band is
            // read left column, then right.
            let mut band: Vec<usize> = Vec::new();
            let flush = |band: &mut Vec<usize>, order: &mut Vec<usize>, blocks: &[Block]| {
                let (l, r): (Vec<usize>, Vec<usize>) = band.iter().partition(|&&i| blocks[i].right <= g);
                order.extend(l);
                order.extend(r);
                band.clear();
            };
            for i in 0..blocks.len() {
                if wide(&blocks[i]) {
                    flush(&mut band, &mut order, &blocks);
                    order.push(i);
                } else {
                    band.push(i);
                }
            }
            flush(&mut band, &mut order, &blocks);
        }
    }
    order
        .iter()
        .map(|&i| blocks[i].lines.iter().map(|l| l.text.trim()).collect::<Vec<_>>().join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

// ------------------------------------------------------------------ lines

#[derive(Debug, Default, Clone)]
struct Clean {
    text: String,
    price: String,
    marks: Vec<String>,
}

fn price_token(t: &str) -> bool {
    let t = t.trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | ',' | ';' | ':' | '-' | '–' | '—' | '|' | '*'));
    if t.is_empty() {
        return false;
    }
    let lower = t.to_lowercase();
    if lower == "mp" || lower == "m.p." || lower == "$" || lower == "£" || lower == "€" {
        return true;
    }
    let currency = t.starts_with(['$', '£', '€']) || t.ends_with('€');
    let core = t.trim_start_matches(['$', '£', '€']).trim_end_matches('€').trim_end_matches('+');
    if core.is_empty() || !core.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',' || c == '/') {
        return false;
    }
    if !core.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return false;
    }
    if currency {
        return true;
    }
    // "12.95", "12,50": two decimals is a price, not an amount.
    if let Some((a, b)) = core.split_once(['.', ',']) {
        return b.len() == 2 && !a.is_empty() && a.len() <= 3 && b.chars().all(|c| c.is_ascii_digit());
    }
    false
}

fn plain_number(t: &str) -> Option<u32> {
    let t = t.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';' | ':' | '-' | '–' | '—' | '|' | '*'));
    if !t.is_empty() && t.len() <= 3 && t.chars().all(|c| c.is_ascii_digit()) {
        t.parse().ok()
    } else {
        None
    }
}

/// "14/18": two sizes' prices (not "1/2", a half).
fn price_pair(t: &str) -> bool {
    let t = t.trim_start_matches(['$', '£', '€']);
    match t.split_once('/') {
        Some((a, b)) => {
            let ok = |s: &str| s.trim_start_matches(['$', '£', '€']).parse::<f64>().is_ok_and(|v| v >= 3.0);
            ok(a) && ok(b)
        }
        None => false,
    }
}

const MARKS: &[&str] = &["v", "vg", "ve", "vgn", "gf", "df", "nf", "gfo", "vo", "vgo", "dfo", "pb"];

fn mark_of(raw: &str) -> Option<String> {
    let t = raw.trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | ',' | '*' | '.' | '/'));
    let upper_ok = t.chars().all(|c| c.is_ascii_uppercase()) || raw.starts_with('(');
    (upper_ok && MARKS.contains(&t.to_lowercase().as_str())).then(|| t.to_uppercase())
}

/// A line with its prices, calorie counts, dot leaders and diet marks taken out.
fn clean_line(line: &str) -> Clean {
    let line: String = line
        .chars()
        .map(|c| match c {
            '…' | '·' | '•' | '_' | '~' | '\t' => ' ',
            _ => c,
        })
        .collect();
    // Dot leaders: "Margherita ........ 14".
    let mut s = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '.' {
            let mut j = i;
            while j < chars.len() && (chars[j] == '.' || chars[j] == ' ') {
                j += 1;
            }
            if chars[i..j].iter().filter(|c| **c == '.').count() >= 3 {
                s.push(' ');
                i = j;
                continue;
            }
        }
        s.push(chars[i]);
        i += 1;
    }
    let toks: Vec<&str> = s.split_whitespace().collect();
    let mut keep = vec![true; toks.len()];
    let mut prices: Vec<(usize, String)> = Vec::new();
    let mut marks: Vec<String> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        let lower = t.to_lowercase();
        let lower = lower.trim_matches(|c: char| !c.is_alphanumeric());
        if price_token(t) || price_pair(t) {
            keep[k] = false;
            prices.push((k, t.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';' | ':' | '-' | '|' | '*')).to_string()));
        } else if matches!(lower, "cal" | "cals" | "kcal" | "calories") && k > 0 && plain_number(toks[k - 1]).is_some() {
            keep[k] = false;
            keep[k - 1] = false;
        } else if let Some(m) = mark_of(t) {
            keep[k] = false;
            marks.push(m);
        } else if lower == "market" && toks.get(k + 1).is_some_and(|n| n.to_lowercase().starts_with("price")) {
            keep[k] = false;
            keep[k + 1] = false;
            prices.push((k, "MP".into()));
        }
    }
    // Whole numbers at the end of the line are prices ("Margherita 14", "Wings 9 15").
    let mut end = toks.len();
    while end > 0 && (!keep[end - 1] || plain_number(toks[end - 1]).is_some() || !toks[end - 1].chars().any(char::is_alphanumeric)) {
        if keep[end - 1] {
            // Not a count of something that follows, at the very end.
            keep[end - 1] = false;
            let p = toks[end - 1].trim_matches(|c: char| !c.is_ascii_digit());
            if !p.is_empty() {
                prices.push((end - 1, p.to_string()));
            }
        }
        end -= 1;
    }
    let text: Vec<&str> = toks.iter().zip(&keep).filter(|(_, k)| **k).map(|(t, _)| *t).collect();
    let text = text.join(" ");
    let text = text.trim_matches(|c: char| matches!(c, '-' | '–' | '—' | '|' | ':' | '*' | '/' | ' ' | '$' | '£' | '€')).to_string();
    // The first price printed (several are sizes).
    prices.sort();
    let price = prices.into_iter().map(|p| p.1).find(|p| !p.is_empty()).unwrap_or_default();
    Clean { text, price, marks }
}

fn word_list(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .map(|w| w.to_lowercase().replace(['\'', '’'], ""))
        .filter(|w| !w.is_empty())
        .collect()
}

/// Section headings: "Starters", "From the grill", "SALADS & BOWLS".
const HEADING_WORDS: &[&str] = &[
    "starters", "starter", "appetizers", "appetisers", "appetizer", "apps", "small", "plates", "large", "big", "shareables",
    "sharing", "share", "shares", "mains", "main", "courses", "course", "entrees", "entrées", "entree", "sides", "side", "dishes",
    "desserts", "dessert", "sweets", "puddings", "drinks", "beverages", "cocktails", "mocktails", "wines", "wine", "beers",
    "beer", "soft", "hot", "cold", "salads", "soups", "sandwiches", "burgers", "pizzas", "pastas", "tacos", "wraps", "bowls",
    "breakfast", "brunch", "lunch", "dinner", "supper", "kids", "kid", "childrens", "children", "menu", "specials", "special",
    "house", "chefs", "chef", "from", "the", "grill", "our", "and", "of", "to", "for", "table", "start", "favorites",
    "favourites", "classics", "signatures", "signature", "selections", "selection", "platters", "combos", "combinations",
    "extras", "add", "ons", "addons", "enhancements", "a", "la", "carte", "handhelds", "mains", "entrées", "noodles", "rice",
    "burritos", "enchiladas", "quesadillas", "curries", "dumplings", "steaks", "grills", "pies", "plant", "based", "vegetarian", "vegan", "seafood", "land", "sea", "oven", "kitchen", "bar", "bites", "snacks", "nibbles",
    "omelettes", "omelets", "flatbreads", "subs", "hoagies", "baskets", "sushi", "rolls", "dim", "sum", "tapas", "antipasti",
    "primi", "secondi", "contorni", "dolci", "&",
];

/// Words that name nothing on the plate: menu talk, not ingredients.
const MENU_TALK: &[&str] = &[
    "tender", "creamy", "crispy", "crisp", "crunchy", "golden", "signature", "classic", "famous", "homestyle", "home", "style",
    "house", "made", "housemade", "chef", "chefs", "special", "our", "delicious", "seasonal", "local", "locally", "sourced",
    "farm", "hand", "handmade", "handcrafted", "crafted", "cut", "wood", "fired", "char", "charred", "chargrilled", "slow",
    "braised", "pan", "seared", "toasted", "melted", "traditional", "authentic", "original", "premium", "gourmet", "artisan",
    "artisanal", "rustic", "juicy", "savory", "savoury", "rich", "hearty", "served", "finished", "drizzled", "tossed",
    "garnished", "accompanied", "choice", "your", "any", "favorite", "favourite", "perfect", "best", "world", "award", "winning",
    "glazed", "marinated", "seasoned", "spiced", "infused", "whipped", "shaved", "blackened", "bed", "atop", "over", "under",
    "alongside", "medley", "duo", "trio", "platter", "basket", "full", "simply", "perfectly", "tossed", "layered", "loaded",
    "smothered", "stacked", "piled", "high", "tasty", "flavorful", "flavourful", "zesty", "tangy", "fluffy", "silky", "velvety",
    "smooth", "warm", "chilled", "daily", "selection", "option", "options", "available", "upon", "request", "ask", "server",
    "into", "onto", "until", "by", "as", "all", "day", "together", "inspired", "twist", "take", "version", "specialty",
    "freshly", "prepared", "cooked", "order", "dressed", "sizzling", "golden", "brown", "browned", "caramelized",
    "caramelised", "pickled", "sauce", "s", "v", "vg", "gf", "df", "n", "w", "oz", "lb", "pc", "pcs", "piece", "pieces",
    "dip", "wild", "smashed", "melt", "sm", "lg", "reg", "small", "large", "regular", "cup", "bowl", "half", "whole", "per", "each", "person", "two", "share",
];

fn is_talk(w: &str) -> bool {
    MENU_TALK.contains(&w) || MENU_TALK.iter().any(|t| kb::singular(t) == kb::singular(w))
}

fn is_heading(text: &str) -> bool {
    let words = word_list(text);
    !words.is_empty() && words.len() <= 5 && words.iter().all(|w| HEADING_WORDS.contains(&w.as_str()))
}

/// Small print, addresses and the like: nothing to score.
fn is_noise(text: &str) -> bool {
    let lower = text.to_lowercase();
    let words = word_list(&lower);
    if lower.contains("www.") || lower.contains("http") || lower.contains(".com") || lower.contains('@') || lower.contains('©') {
        return true;
    }
    let digits = text.chars().filter(|c| c.is_ascii_digit()).count();
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    if digits >= 7 && letters < 12 {
        return true; // a phone number
    }
    const PHRASES: &[&str] = &[
        "consuming raw", "undercooked", "gratuity", "service charge", "inform your server", "let your server", "food allerg",
        "allergen", "subject to change", "prices include", "prices exclude", "follow us", "instagram", "facebook", "reservation",
        "open daily", "opening hours", "gift card", "catering", "split plate", "parties of", "please ask", "please note",
        "please let", "we cannot guarantee", "may contain traces", "cross contact", "cross-contact", "foodborne", "thank you",
        "all major credit",
    ];
    if PHRASES.iter().any(|p| lower.contains(p)) {
        return true;
    }
    matches!(words.first().map(String::as_str), Some("tax" | "vat" | "tel" | "phone" | "est" | "hours"))
}

/// "Add chicken 4", "+ avocado", "Sub gluten-free bun": options, not dishes.
fn is_addon(text: &str) -> bool {
    let t = text.trim_start();
    if t.starts_with('+') {
        return true;
    }
    let words = word_list(t);
    // "Extra virgin olive oil, garlic…" is what's in a dish.
    if words.first().is_some_and(|w| w == "extra") && words.get(1).is_some_and(|w| matches!(w.as_str(), "virgin" | "lean" | "dry" | "old" | "sharp" | "mature" | "aged" | "firm" | "crispy" | "large" | "thick" | "fine")) {
        return false;
    }
    matches!(
        words.first().map(String::as_str),
        Some("add" | "adds" | "extra" | "extras" | "upgrade" | "sub" | "substitute" | "substitutions" | "swap" | "addons")
    ) || words.len() >= 2 && words[0] == "make" && words[1] == "it"
}

/// Starts like a description rather than a dish's name.
fn looks_like_description(text: &str) -> bool {
    let first = text.chars().find(|c| c.is_alphabetic());
    if first.is_some_and(|c| c.is_lowercase()) {
        return true;
    }
    let words = word_list(text);
    if text.contains(',') || words.len() > 7 {
        return true;
    }
    matches!(
        words.first().map(String::as_str),
        Some("with" | "served" | "topped" | "tossed" | "choice" | "made" | "finished" | "drizzled" | "comes" | "includes" | "in" | "on" | "a" | "an")
    )
}

/// "CHICKEN TIKKA MASALA" → "Chicken Tikka Masala"; other names as written.
fn tidy_name(s: &str) -> String {
    let letters: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
    let s = s.trim().trim_end_matches([',', ':', '-']).trim();
    if letters.len() > 3 && letters.iter().all(|c| c.is_uppercase()) {
        let mut out = String::with_capacity(s.len());
        let mut start = true;
        for c in s.chars() {
            if c.is_alphabetic() {
                if start {
                    out.extend(c.to_uppercase());
                } else {
                    out.extend(c.to_lowercase());
                }
                start = false;
            } else {
                out.push(c);
                start = c != '\'' && c != '’';
            }
        }
        out
    } else {
        s.to_string()
    }
}

/// "Margherita - tomato, mozzarella, basil": the name and the description.
fn split_name(text: &str) -> Option<(String, String)> {
    for sep in [" - ", " – ", " — ", ": ", " | "] {
        if let Some((a, b)) = text.split_once(sep) {
            let a = a.trim();
            let b = b.trim();
            if !a.is_empty() && !b.is_empty() && word_list(a).len() <= 6 && !looks_like_description(a) {
                return Some((a.to_string(), b.to_string()));
            }
        }
    }
    None
}

// ------------------------------------------------------------------ splitting

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    pub name: String,
    pub description: String,
    pub price: String,
    pub marks: Vec<String>,
    pub page: u32,
    /// What the menu says about the whole section ("Served on corn
    /// tortillas with onion & cilantro"), counted with the dish.
    pub context: String,
    section: u32,
}

#[derive(Clone)]
struct Line {
    clean: Clean,
    block_start: bool,
    desc: bool,
}

#[derive(PartialEq, Clone, Copy)]
enum Layout {
    /// "Margherita ..... 14" then its description.
    PriceOnName,
    /// The name, then the description ending with the price.
    PriceAfterDescription,
    /// No prices on the lines to go by.
    Unpriced,
}

/// The dishes on a menu's pages (text, a page each; blank lines separate blocks).
pub fn split_menu(pages: &[String]) -> (Vec<Entry>, u32) {
    let mut out: Vec<Entry> = Vec::new();
    let mut skipped = 0u32;
    let mut section = 0u32;
    let mut notes: Vec<(u32, String)> = Vec::new();
    for (pi, page) in pages.iter().enumerate() {
        section += 1;
        let mut lines: Vec<Line> = Vec::new();
        let mut block_start = true;
        for raw in page.lines() {
            if raw.trim().is_empty() {
                block_start = true;
                continue;
            }
            let clean = clean_line(raw);
            let text = &clean.text;
            let letters = text.chars().filter(|c| c.is_alphabetic()).count();
            if text.is_empty() || letters < 2 {
                // A price on its own goes with the dish before it.
                if !clean.price.is_empty() {
                    if let Some(l) = lines.last_mut() {
                        if l.clean.price.is_empty() {
                            l.clean.price = clean.price.clone();
                        }
                    }
                }
                skipped += 1;
                continue;
            }
            if is_noise(text) || is_addon(text) || (is_heading(text) && clean.price.is_empty()) {
                skipped += 1;
                // A heading ends the dish before it.
                lines.push(Line { clean: Clean::default(), block_start: true, desc: false });
                block_start = true;
                continue;
            }
            let desc = looks_like_description(text) && split_name(text).is_none();
            lines.push(Line { clean, block_start, desc });
            block_start = false;
        }

        let priced_names = lines.iter().filter(|l| !l.clean.price.is_empty() && !l.desc).count();
        let priced_descs = lines.iter().filter(|l| !l.clean.price.is_empty() && l.desc).count();
        let layout = if priced_names + priced_descs < 2 {
            Layout::Unpriced
        } else if priced_names >= priced_descs {
            Layout::PriceOnName
        } else {
            Layout::PriceAfterDescription
        };

        let mut cur: Option<Entry> = None;
        let mut closed = false;
        let mut finish = |cur: &mut Option<Entry>, out: &mut Vec<Entry>| {
            let Some(e) = cur.take() else { return };
            // On a menu with prices, a name with no price or description is a
            // heading ("Burritos"); a description with no name that starts
            // "Served on…" is about the whole section.
            let heading = layout != Layout::Unpriced && e.price.is_empty() && e.description.is_empty();
            let section_note = e.name.is_empty()
                && matches!(
                    word_list(&e.description).first().map(String::as_str),
                    Some("served" | "all" | "comes" | "come" | "includes" | "every" | "each")
                );
            if section_note {
                notes.push((e.section, e.description));
            } else if !heading {
                out.push(e);
            }
        };
        for l in &lines {
            if l.clean.text.is_empty() {
                finish(&mut cur, &mut out);
                section += 1;
                closed = false;
                continue;
            }
            let c = &l.clean;
            let (name, desc) = match split_name(&c.text) {
                Some((n, d)) => (Some(n), Some(d)),
                None if l.desc => (None, Some(c.text.clone())),
                None => (Some(c.text.clone()), None),
            };
            let priced = !c.price.is_empty();
            let starts_new = match (&cur, layout) {
                (None, _) => true,
                (Some(_), _) if name.is_some() && desc.is_some() => true,
                (Some(_), Layout::PriceOnName) => {
                    if priced && name.is_some() {
                        true
                    } else {
                        // Unpriced lines are the description, unless a name-like
                        // line starts a new block after a description.
                        let e = cur.as_ref().unwrap();
                        name.is_some() && l.block_start && (!e.description.is_empty() || !e.price.is_empty())
                    }
                }
                (Some(e), Layout::PriceAfterDescription) => {
                    closed || (name.is_some() && l.block_start && !e.description.is_empty())
                }
                (Some(e), Layout::Unpriced) => {
                    name.is_some() && (l.block_start || !e.description.is_empty() || !e.price.is_empty() || !continues(&e.name))
                }
            };
            if starts_new {
                finish(&mut cur, &mut out);
                closed = false;
                cur = Some(Entry {
                    name: name.clone().unwrap_or_default(),
                    description: desc.clone().unwrap_or_default(),
                    price: c.price.clone(),
                    marks: c.marks.clone(),
                    page: pi as u32,
                    section,
                    context: String::new(),
                });
            } else if let Some(e) = cur.as_mut() {
                let more = match (&name, &desc) {
                    (Some(n), None) if e.description.is_empty() && continues(&e.name) => {
                        e.name = format!("{} {}", e.name, n);
                        None
                    }
                    (Some(n), _) => Some(n.clone()),
                    (None, Some(d)) => Some(d.clone()),
                    (None, None) => None,
                };
                if let Some(m) = more {
                    e.description = if e.description.is_empty() {
                        m
                    } else if e.description.ends_with([',', ';']) {
                        format!("{} {}", e.description, m)
                    } else if e.description.ends_with('-') {
                        format!("{}{}", e.description.trim_end_matches('-'), m)
                    } else {
                        format!("{} {}", e.description, m)
                    };
                }
                if e.price.is_empty() {
                    e.price = c.price.clone();
                }
                e.marks.extend(c.marks.iter().cloned());
            }
            if priced && layout == Layout::PriceAfterDescription {
                closed = true;
            }
        }
        finish(&mut cur, &mut out);
    }

    // Tidy, drop what isn't a dish, and drop repeats.
    let mut seen: HashSet<String> = HashSet::new();
    let mut entries = Vec::new();
    for mut e in out {
        e.context = notes.iter().filter(|n| n.0 == e.section).map(|n| n.1.as_str()).collect::<Vec<_>>().join(", ");
        e.name = tidy_name(&e.name);
        e.description = e.description.trim().to_string();
        if e.name.is_empty() {
            // A description with no name: its first words name it.
            let words: Vec<&str> = e.description.split_whitespace().collect();
            let mut n = words.iter().take(6).copied().collect::<Vec<_>>().join(" ");
            if words.len() > 6 {
                n.push('…');
            }
            e.name = n.trim_end_matches(',').to_string();
        }
        e.marks.sort();
        e.marks.dedup();
        let key = format!("{}|{}", e.name.to_lowercase(), e.description.to_lowercase());
        if word_list(&e.name).iter().all(|w| w.len() < 2) || !seen.insert(key) {
            continue;
        }
        entries.push(e);
        if entries.len() >= 400 {
            break;
        }
    }
    (entries, skipped)
}

/// A name that runs on to the next line ("Chicken &", "Fish and").
fn continues(name: &str) -> bool {
    let t = name.trim_end();
    t.ends_with('&') || t.ends_with(',') || t.ends_with('-') || matches!(word_list(t).last().map(String::as_str), Some("and" | "with" | "of" | "in" | "on"))
}

// ------------------------------------------------------------------ scoring

fn is_dish(kb: &Kb, f: usize) -> bool {
    !kb.food(f).recipe.is_empty()
}

fn add_parts(kb: &Kb, f: usize, into: &mut BTreeSet<usize>, depth: usize) {
    if depth > 6 {
        return;
    }
    for (p, _) in &kb.food(f).recipe {
        if into.insert(*p) {
            add_parts(kb, *p, into, depth + 1);
        }
    }
}

/// Unrecognised words that matter: menu talk taken out.
fn real_unknowns(runs: Vec<String>) -> Vec<String> {
    runs.into_iter()
        .filter_map(|run| {
            let kept: Vec<&str> = run
                .split_whitespace()
                .filter(|w| {
                    let lw = w.to_lowercase();
                    let lw = lw.trim_matches(|c: char| !c.is_alphanumeric());
                    !lw.is_empty() && !lw.chars().all(|c| c.is_ascii_digit()) && !is_talk(&kb::singular(lw)) && !is_talk(lw)
                })
                .collect();
            (!kept.is_empty()).then(|| kept.join(" "))
        })
        .collect()
}

fn side_portion(kb: &Kb, it: &mut Item) {
    let Some(f) = it.food else { return };
    // The menu says how much: "8 oz sirloin", "two eggs".
    if it.measured {
        return;
    }
    let food = kb.food(f);
    let side = food.unit_g("side").unwrap_or(food.serving_g() * 0.5);
    if it.grams > side {
        it.grams = side;
        it.amount = "a side portion".into();
    }
}

/// The parts of a dish's name that are each a main thing: "Eggs & Bacon",
/// "Burger with Fries" (but "Fish and Chips" is one dish).
fn name_parts(name: &str) -> Vec<String> {
    let (whole, _, _) = analyze::parse_meal(name);
    if whole.iter().filter(|i| i.food.is_some()).count() < 2 {
        return vec![name.to_string()];
    }
    let mut parts = vec![String::new()];
    for w in name.split_whitespace() {
        let lw = w.to_lowercase();
        if matches!(lw.as_str(), "&" | "and" | "with" | "w/" | "+" | "/" | "n" | "or") {
            parts.push(String::new());
            continue;
        }
        let last = parts.last_mut().unwrap();
        last.push(' ');
        last.push_str(w.trim_end_matches(','));
        if w.ends_with(',') {
            parts.push(String::new());
        }
    }
    parts.retain(|p| !p.trim().is_empty());
    parts
}

/// The foods in a menu dish. In its name, the last food is the main thing
/// (a serving of it) and the ones before it say what kind (a side portion
/// each: "Buttermilk Pancakes", "Chicken Caesar Salad"). The description
/// adds what the dish's recipe doesn't already have, as side portions;
/// with nothing recognised in the name, the description is the dish.
pub fn dish_items(name: &str, description: &str) -> (Vec<Item>, Vec<String>) {
    let kb = kb::kb();
    let mut items: Vec<Item> = Vec::new();
    let mut covered: BTreeSet<usize> = BTreeSet::new();
    let mut name_unknown = Vec::new();
    for part in name_parts(name) {
        let (part_items, unknown, _) = analyze::parse_meal(&part);
        name_unknown.extend(unknown);
        // One food said twice is one food ("Sirloin Steak").
        let mut foods: Vec<Item> = Vec::new();
        for it in part_items.into_iter().filter(|i| i.food.is_some_and(|f| !covered.contains(&f))) {
            match foods.iter_mut().find(|o| o.food == it.food) {
                Some(o) if it.measured && !o.measured => *o = it,
                Some(_) => {}
                None => foods.push(it),
            }
        }
        let n = foods.len();
        for (k, mut it) in foods.into_iter().enumerate() {
            let f = it.food.unwrap();
            // Unless it's part of the one before.
            if !covered.insert(f) {
                continue;
            }
            add_parts(kb, f, &mut covered, 0);
            if k + 1 < n {
                side_portion(kb, &mut it);
            }
            items.push(it);
        }
    }
    let named = !items.is_empty();
    let (desc_items, desc_unknown, _) = analyze::parse_meal(description);
    // Nothing in the name: the description's dishes are the main thing.
    let mut desc_dish = false;
    if !named {
        for it in desc_items.iter().filter(|i| i.food.is_some_and(|f| is_dish(kb, f))) {
            let f = it.food.unwrap();
            if covered.insert(f) {
                add_parts(kb, f, &mut covered, 0);
                items.push(it.clone());
                desc_dish = true;
            }
        }
    }
    for mut it in desc_items {
        let Some(f) = it.food else { continue };
        if !covered.insert(f) {
            // How much of what the name says: "Steak Frites", "8 oz sirloin, fries".
            if let Some(o) = items.iter_mut().find(|o| o.food == Some(f) && !o.measured && it.measured) {
                (o.grams, o.amount, o.measured) = (it.grams, it.amount, true);
            }
            continue;
        }
        if named || desc_dish {
            side_portion(kb, &mut it);
        }
        items.push(it);
    }
    let mut unknown = real_unknowns(name_unknown);
    unknown.extend(real_unknowns(desc_unknown));
    (items, unknown)
}

/// Meal text that DietRx reads back as these items.
fn meal_text(items: &[Item]) -> String {
    let kb = kb::kb();
    items
        .iter()
        .filter_map(|it| {
            let made: String = it.free.iter().map(|f| format!("{} ", f.text)).collect();
            it.food.map(|f| format!("{} g {made}{}", (it.grams * 10.0).round() / 10.0, kb.food(f).name))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn analyze_entry(e: &Entry, position: u32, chosen: &[ChosenCondition]) -> MenuItem {
    let described = if e.context.is_empty() { e.description.clone() } else { format!("{}, {}", e.description, e.context) };
    let (items, unknown) = dish_items(&e.name, &described);
    let text = meal_text(&items);
    let mut analysis = analyze::score(items, unknown.clone(), chosen, None, false);
    analysis.title = e.name.clone();
    let coverage = analysis.coverage;
    let overall = analysis.overall.max(1);
    MenuItem {
        name: e.name.clone(),
        description: e.description.clone(),
        price: e.price.clone(),
        page: e.page,
        position,
        overall,
        level: level_of(overall),
        flagged: analysis
            .scores
            .iter()
            .filter(|s| s.score >= 4)
            .map(|s| ScoreChip { id: s.id.clone(), name: s.name.clone(), score: s.score })
            .collect(),
        coverage,
        unrecognized: unknown,
        marks: e.marks.clone(),
        context: e.context.clone(),
        analysis,
        meal_text: text,
    }
}

/// Every dish on the menu, least concern first.
pub fn analyze_menu(pages: &[String], chosen: &[ChosenCondition]) -> MenuAnalysis {
    let (entries, skipped) = split_menu(pages);
    let mut items: Vec<MenuItem> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| analyze_entry(e, i as u32, chosen))
        // A line of nothing recognisable with no price or description is a
        // title, not a dish ("The Corner Bistro").
        .filter(|m| m.coverage != Coverage::None || !m.price.is_empty() || !m.description.is_empty())
        .collect();
    let rank = |c: Coverage| match c {
        Coverage::Full => 0,
        Coverage::Partial => 1,
        Coverage::None => 2,
    };
    let total = |m: &MenuItem| m.analysis.scores.iter().map(|s| s.exact).sum::<f64>();
    items.sort_by(|a, b| {
        (a.coverage == Coverage::None)
            .cmp(&(b.coverage == Coverage::None))
            .then(a.overall.cmp(&b.overall))
            .then(rank(a.coverage).cmp(&rank(b.coverage)))
            .then(total(a).partial_cmp(&total(b)).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.position.cmp(&b.position))
    });
    MenuAnalysis { items, skipped_lines: skipped }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cond(ids: &[&str]) -> Vec<ChosenCondition> {
        ids.iter().map(|id| ChosenCondition { id: id.to_string(), strictness: Strictness::Standard }).collect()
    }

    fn names(pages: &[&str]) -> Vec<(String, String, String)> {
        let pages: Vec<String> = pages.iter().map(|s| s.to_string()).collect();
        split_menu(&pages).0.into_iter().map(|e| (e.name, e.description, e.price)).collect()
    }

    const BISTRO: &str = include_str!("../tests/menus/bistro.txt");
    const DINER: &str = include_str!("../tests/menus/diner.txt");

    #[test]
    fn prices_and_leaders_come_off() {
        let c = clean_line("Margherita Pizza ........ 15 (V)");
        assert_eq!((c.text.as_str(), c.price.as_str()), ("Margherita Pizza", "15"));
        assert_eq!(c.marks, vec!["V"]);
        let c = clean_line("smashed avocado on sourdough, poached egg $12.00");
        assert_eq!((c.text.as_str(), c.price.as_str()), ("smashed avocado on sourdough, poached egg", "$12.00"));
        let c = clean_line("Wings 9 / 15");
        assert_eq!((c.text.as_str(), c.price.as_str()), ("Wings", "9"));
        let c = clean_line("Pizza 14/18");
        assert_eq!((c.text.as_str(), c.price.as_str()), ("Pizza", "14/18"));
        let c = clean_line("Half Chicken 650 cal 16.50");
        assert_eq!((c.text.as_str(), c.price.as_str()), ("Half Chicken", "16.50"));
        // Amounts that aren't prices stay.
        assert_eq!(clean_line("3 Egg Omelette").text, "3 Egg Omelette");
        assert_eq!(clean_line("8 oz sirloin, fries").text, "8 oz sirloin, fries");
        assert_eq!(clean_line("Oysters MP").price, "MP");
    }

    #[test]
    fn prices_on_the_name_line() {
        let n = names(&[BISTRO]);
        let tikka = n.iter().find(|e| e.0 == "Chicken Tikka Masala").unwrap();
        assert_eq!(tikka.2, "18.95");
        assert!(tikka.1.starts_with("tender chicken") && tikka.1.ends_with("basmati rice"), "{tikka:?}");
        // Headings, add-ons, the address and the small print are left out.
        for skip in ["Starters", "Mains", "Desserts", "Add chicken", "Consuming", "Please", "Est"] {
            assert!(!n.iter().any(|e| e.0.starts_with(skip) || e.1.starts_with(skip)), "{skip}: {n:?}");
        }
        assert!(n.iter().any(|e| e.0 == "Soup of the Day" && e.1.is_empty()));
        assert_eq!(n.iter().filter(|e| e.0 == "Chicken Wings").count(), 1);
    }

    #[test]
    fn prices_after_the_description() {
        let n = names(&[DINER]);
        assert_eq!(n.len(), 8, "{n:?}");
        assert_eq!(n[0], ("Two Eggs Any Style".into(), "with home fries and toast".into(), "$9.50".into()));
        assert_eq!(n[5].0, "BLT");
        assert!(!n.iter().any(|e| e.0.contains("Upgrade")));
    }

    #[test]
    fn unpriced_menus_and_one_line_dishes() {
        let n = names(&["MAINS\nFish Tacos\ncorn tortillas, cabbage, lime crema\nVeggie Burger\nblack bean patty, avocado\n\nPENNE ARRABBIATA - tomato, chilli, garlic"]);
        assert_eq!(n.len(), 3, "{n:?}");
        assert_eq!(n[0].0, "Fish Tacos");
        assert_eq!(n[1], ("Veggie Burger".into(), "black bean patty, avocado".into(), String::new()));
        assert_eq!(n[2], ("Penne Arrabbiata".into(), "tomato, chilli, garlic".into(), String::new()));
    }

    #[test]
    fn a_price_on_its_own_line_joins_its_dish() {
        let n = names(&["Lentil Soup\n9\n\nFalafel Plate\nhummus, pita, salad\n12"]);
        assert_eq!(n[0], ("Lentil Soup".into(), String::new(), "9".into()));
        assert_eq!(n[1].2, "12");
    }

    #[test]
    fn descriptions_are_not_counted_twice() {
        let (items, _) = dish_items("Chicken Tikka Masala", "tender chicken in a creamy tomato sauce with garlic, ginger");
        let kb = kb::kb();
        let foods: Vec<&str> = items.iter().map(|i| kb.food(i.food.unwrap()).name.as_str()).collect();
        assert_eq!(foods[0], "indian curry");
        assert!(!foods.contains(&"chicken") && !foods.contains(&"garlic") && !foods.contains(&"ginger"), "{foods:?}");
        // The price isn't an amount.
        let a = analyze_menu(&["Chicken Tikka Masala - chicken, spices 16.95".to_string()], &cond(&["low_fodmap"]));
        assert!(a.items[0].analysis.items.iter().all(|i| i.grams < 400.0), "{:?}", a.items[0].analysis.items);
    }

    #[test]
    fn a_note_about_the_section_counts_for_its_dishes() {
        let menu = "TACOS\nServed on corn tortillas with onion & cilantro\nCarne Asada $4.50\nPollo $4.00\n\nDRINKS\nHorchata 4\nLemonade 4";
        let (e, _) = split_menu(&[menu.to_string()]);
        assert_eq!(e.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["Carne Asada", "Pollo", "Horchata", "Lemonade"]);
        assert!(e[0].context.starts_with("Served on corn tortillas"));
        assert!(e[2].context.is_empty());
        let a = analyze_menu(&[menu.to_string()], &cond(&["gluten_free"]));
        let asada = a.items.iter().find(|m| m.name == "Carne Asada").unwrap();
        assert!(asada.analysis.items.iter().any(|i| i.food == "corn tortilla"), "{:?}", asada.analysis.items);
    }

    #[test]
    fn a_dish_known_only_by_its_description() {
        let (items, unknown) = dish_items("The Farmhouse", "two eggs, bacon, sourdough toast");
        assert_eq!(items.len(), 3);
        assert_eq!(unknown, vec!["Farmhouse"]);
    }

    #[test]
    fn safest_first() {
        let pages = vec![BISTRO.to_string(), DINER.to_string()];
        let a = analyze_menu(&pages, &cond(&["gluten_free"]));
        let scores: Vec<u8> = a.items.iter().filter(|m| m.coverage != Coverage::None).map(|m| m.overall).collect();
        assert!(scores.windows(2).all(|w| w[0] <= w[1]), "{scores:?}");
        // Not recognised at all: last, whatever its score.
        assert_eq!(a.items.last().unwrap().name, "Soup of the Day");
        assert_eq!(a.items.last().unwrap().coverage, Coverage::None);
        let find = |n: &str| a.items.iter().find(|m| m.name == n).unwrap();
        assert!(find("Grilled Salmon").overall <= 3);
        assert!(find("Steak Frites").overall <= 3);
        assert_eq!(find("Margherita Pizza").overall, 10);
        assert_eq!(find("Classic Cheeseburger").overall, 10);
        assert_eq!(find("Margherita Pizza").marks, vec!["V"]);
        assert_eq!(find("Margherita Pizza").page, 0);
        assert_eq!(find("BLT").page, 1);
        // The restaurant's name isn't a dish.
        assert!(!a.items.iter().any(|m| m.name.contains("Bistro")));
    }

    #[test]
    fn logged_text_reads_back_the_same() {
        let pages = vec![BISTRO.to_string(), DINER.to_string()];
        let c = cond(&["gluten_free", "low_fodmap", "dairy_free", "headache", "blood_sugar"]);
        for m in analyze_menu(&pages, &c).items.iter().filter(|m| m.coverage != Coverage::None) {
            let again = analyze::analyze_text(&m.meal_text, &c);
            assert_eq!(again.overall, m.overall, "{}: {}", m.name, m.meal_text);
            assert!(again.unrecognized.is_empty(), "{}: {:?}", m.meal_text, again.unrecognized);
        }
    }

    fn line(text: &str, block: u32, left: i32, top: i32, right: i32) -> OcrLine {
        OcrLine { text: text.into(), block, left, top, right, bottom: top + 20 }
    }

    #[test]
    fn two_columns_read_one_at_a_time() {
        let lines = vec![
            line("STARTERS", 0, 0, 0, 1000),
            line("Hummus", 1, 0, 50, 300),
            line("chickpeas, tahini", 1, 0, 72, 350),
            line("Salads", 2, 600, 50, 900),
            line("Greek Salad", 2, 600, 72, 900),
            line("Wings", 3, 0, 200, 300),
            line("celery", 3, 0, 222, 300),
            line("Cobb Salad", 4, 600, 200, 900),
        ];
        let t = page_text(&lines);
        let order: Vec<&str> = t.lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(order, vec!["STARTERS", "Hummus", "chickpeas, tahini", "Wings", "celery", "Salads", "Greek Salad", "Cobb Salad"]);
    }

    #[test]
    fn centred_menus_stay_one_column() {
        let lines = vec![
            line("Hummus", 0, 400, 0, 600),
            line("Wings", 1, 420, 100, 580),
            line("Greek Salad", 2, 350, 200, 650),
            line("Cobb Salad", 3, 370, 300, 630),
        ];
        let t = page_text(&lines);
        assert_eq!(t.lines().filter(|l| !l.is_empty()).collect::<Vec<_>>(), vec!["Hummus", "Wings", "Greek Salad", "Cobb Salad"]);
    }

    #[test]
    fn a_column_of_prices_goes_back_on_its_dishes() {
        let lines = vec![
            line("Hummus", 0, 0, 0, 200),
            line("Wings", 0, 0, 40, 200),
            line("8", 1, 800, 2, 830),
            line("$12.50", 1, 800, 41, 880),
        ];
        let t = page_text(&lines);
        assert_eq!(t, "Hummus 8\nWings $12.50");
    }

    #[test]
    fn curly_apostrophes_and_extra_virgin() {
        assert_eq!(word_list("Chef’s Specials — today's"), ["chefs", "specials", "todays"]);
        assert_eq!(word_list("' ’ a"), ["a"]);
        assert!(is_heading("Chef’s Specials") && is_heading("Chef's Specials"));
        assert!(!is_addon("Extra virgin olive oil, garlic, chilli"));
        assert!(is_addon("Extra cheese 1.50") && is_addon("+ avocado") && is_addon("Add chicken"));
    }

    #[test]
    fn amounts_the_menu_gives() {
        let grams = |n: &str, d: &str| dish_items(n, d).0.iter().map(|i| i.grams.round()).collect::<Vec<_>>();
        assert_eq!(grams("Steak Frites", "8 oz sirloin, fries")[0], 224.0);
        assert_eq!(grams("Surf & Turf", "6 oz filet mignon, 3 grilled shrimp"), [168.0, 18.0]);
        assert_eq!(grams("16 oz Ribeye Steak", ""), [448.0]);
        // One food said twice is a serving of it, not a side.
        assert_eq!(grams("Sirloin Steak", "")[0], 120.0);
        // Three kinds, not three slices.
        assert_eq!(grams("Three Cheese Ravioli", "")[0], 21.0);
    }
}
