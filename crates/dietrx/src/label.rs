//! Packaged foods: reading an ingredient list (typed, or from a photo by
//! OCR), a nutrition panel, and an Open Food Facts product.
//!
//! An ingredient list is in order of weight, so the amounts are estimated
//! from each ingredient's place: the first is the biggest share, each next
//! one smaller; those after "contains 2% or less of" get about 1% each; and
//! additives can never be more than they ever are (the `cap=` in foods.txt).
//! The nutrition panel, when there is one, then takes over for the nutrients.

use crate::analyze::{self, Item};
use crate::kb::{self, Tok};
use crate::model::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Ingredient {
    pub name: String,
    pub children: Vec<Ingredient>,
    /// After "contains 2% or less of".
    pub minor: bool,
}

/// Where an ingredient list ends, whatever comes first.
const STOP_AT: &[&str] = &[
    "allergens:", "allergen information", "allergy advice", "may contain", "manufactured in", "manufactured on", "produced in",
    "processed in", "made in a facility", "made on shared", "packed in a facility", "distributed by", "storage:", "store in",
    "keep refrigerated", "best before", "warning:", "directions:", "serving suggestion",
    // The nutrition panel ("nutritional yeast" is an ingredient).
    "nutrition facts", "nutrition information", "nutritional information", "nutrition:", "nutrition per", "typical values", "serving size",
    "servings per", "amount per", "calories", "total fat", "% daily value",
];

/// After "contains": an amount ("contains 2% or less of"), so still the list.
fn is_amount(rest: &str) -> bool {
    let rest = rest.trim_start_matches([':', ' ']);
    rest.starts_with(|c: char| c.is_ascii_digit()) || rest.starts_with("less") || rest.starts_with("one or more") || rest.starts_with("no more than")
}

/// Where the ingredient list starts: after "Ingredients:", or failing that
/// "Ingredients" on a line of its own, or failing that the first mention
/// ("Our ingredients are simple" isn't the heading when there's a real one).
fn list_start(lower: &str) -> Option<usize> {
    const NAMES: &[&str] = &["ingredients", "ingredient", "ingrédients", "ingredientes"];
    let mut best: Option<(u8, usize)> = None;
    for name in NAMES {
        for (i, _) in lower.match_indices(name) {
            let rest = &lower[i + name.len()..];
            if rest.starts_with(char::is_alphabetic) {
                continue;
            }
            let own_line = lower[..i].trim_end_matches(' ').chars().last().is_none_or(|c| c == '\n') && rest.trim_start_matches(' ').starts_with('\n');
            let rank = if rest.trim_start_matches(' ').starts_with(':') {
                0
            } else if own_line {
                1
            } else {
                2
            };
            let at = i + name.len();
            if best.is_none_or(|b| (rank, at) < b) {
                best = Some((rank, at));
            }
        }
    }
    best.map(|b| b.1)
}

/// The part of (lower case) label text that is the ingredient list.
fn list_range(lower: &str) -> (usize, usize) {
    let start = list_start(lower).unwrap_or(0);
    let start = start + (lower[start..].len() - lower[start..].trim_start_matches([':', ' ', '\n', '-', '.']).len());
    let body = &lower[start..];
    let mut depth = 0u32;
    let mut before = ' ';
    for (i, c) in body.char_indices() {
        let word_start = !before.is_alphanumeric();
        before = c;
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if !word_start {
            continue;
        }
        let rest = &body[i..];
        if STOP_AT.iter().any(|s| rest.starts_with(s)) {
            return (start, start + i);
        }
        if let Some(after) = rest.strip_prefix("contains").filter(|a| a.starts_with([':', ' ', '\n'])) {
            // "chocolate (contains milk)" is still the list.
            let in_brackets = depth > 0 && after.find([')', ']', '}']).is_some_and(|k| k < 200);
            if !in_brackets && !is_amount(after) {
                return (start, start + i);
            }
        }
    }
    (start, lower.len())
}

/// The ingredient list in a block of label text, and its "Contains:" allergens.
pub fn find_ingredients(text: &str) -> (String, Vec<String>) {
    let lower = text.to_lowercase();
    let (start, end) = list_range(&lower);
    // A second list ("Filling ingredients: …") goes on from the first.
    let list = lower[start..end].replace("ingredients:", ", ");
    (list, contains_line(&lower))
}

/// "Contains: wheat, milk and soy." → ["wheat", "milk", "soy"]
fn contains_line(lower: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, k) in lower.match_indices("contains") {
        if is_amount(&lower[i + k.len()..]) || lower[..i].ends_with(char::is_alphabetic) {
            continue;
        }
        let rest = lower[i + k.len()..].trim_start_matches([':', ' ', '\n']);
        // To the end of the sentence, or of the bracket it's in; a line
        // break ends it too, unless the list plainly goes on after it.
        let mut depth = 0u32;
        let mut line = String::new();
        for (j, c) in rest.char_indices() {
            match c {
                '.' => break,
                '(' => depth += 1,
                ')' if depth == 0 => break,
                ')' => depth -= 1,
                '\n' => {
                    let so_far = line.trim_end();
                    let next = rest[j..].trim_start().split([',', '.', ';', '\n']).next().unwrap_or("").trim();
                    let goes_on = so_far.is_empty() || so_far.ends_with([',', '&', '(']) || so_far.ends_with(" and");
                    if !goes_on && !next.starts_with("and ") && !next.starts_with('&') && allergen_exact(next).is_none() {
                        break;
                    }
                    line.push(' ');
                    continue;
                }
                _ => {}
            }
            line.push(c);
        }
        // "may contain" is about traces: not counted.
        let line = line.split("may contain").next().unwrap_or("");
        for part in line.split([',', ';', '&', '(', ')', ':']).flat_map(|p| p.split(" and ")) {
            let w = part.trim().trim_start_matches("and ").trim_matches(|c: char| !c.is_alphanumeric()).to_string();
            if !w.is_empty() && w.len() < 30 && !out.contains(&w) {
                out.push(w);
            }
        }
    }
    out
}

/// "Contains 2% or less of: salt" → "salt"; None when it isn't such a marker.
/// (What's in brackets is about one ingredient: "salt (less than 2%)".)
fn after_minor_marker(part: &str) -> Option<String> {
    let head = part.split('(').next().unwrap_or("").to_lowercase();
    // The same place in the part as written, when lower case kept its length.
    if head.len() > part.len() || !part.is_char_boundary(head.len()) {
        return None;
    }
    let less = ["less than", "or less", "no more than"].iter().filter_map(|m| head.find(m).map(|i| i + m.len())).max()?;
    let percent = ["%", "percent"].iter().filter_map(|m| head.find(m).map(|i| i + m.len())).max();
    if percent.is_none() && !head.contains(" of") {
        return None;
    }
    let mut at = less.max(percent.unwrap_or(0));
    loop {
        let rest = &head[at..];
        let skip = rest.len() - rest.trim_start_matches([' ', ':', '-']).len();
        let word = ["of", "each", "the", "following", "ingredients", "by weight"]
            .iter()
            .find(|w| rest[skip..].strip_prefix(**w).is_some_and(|r| !r.starts_with(char::is_alphanumeric)));
        at += skip;
        match word {
            Some(w) => at += w.len(),
            None => break,
        }
    }
    part.get(at..).map(|r| r.trim().to_string())
}

/// An ingredient list as a tree: "enriched flour (wheat flour, niacin), sugar".
pub fn parse_ingredients(list: &str) -> Vec<Ingredient> {
    // OCR line breaks: "hydro-\nlyzed" is one word; other breaks are spaces.
    let s = list.replace("-\n", "").replace('\n', " ").replace(['[', '{'], "(").replace([']', '}'], ")");
    let s = s.replace(" and/or ", ", ").replace("and/or", ",");
    let mut minor = false;
    parse_level(&s, &mut minor, 0)
}

/// Brackets inside brackets, no deeper than any real label goes.
const MAX_DEPTH: usize = 12;

fn parse_level(s: &str, minor: &mut bool, level: usize) -> Vec<Ingredient> {
    let mut out = Vec::new();
    let mut depth = 0u32;
    let mut cur = String::new();
    let mut parts: Vec<String> = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        // Not the end of an ingredient: "12.5%", "0,5%", "Yellow No. 5".
        let digit = |k: usize| chars.get(k).is_some_and(|c| c.is_ascii_digit());
        let in_number = i > 0 && digit(i - 1) && digit(i + 1);
        let numbered = c == '.' && (digit(i + 1) || chars.get(i + 1) == Some(&' ') && digit(i + 2)) && cur.to_lowercase().ends_with(" no");
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(c);
            }
            ',' | ';' | '.' if depth == 0 && !in_number && !numbered => parts.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    parts.push(cur);
    for part in parts {
        let mut p = part.trim().to_string();
        if p.is_empty() {
            continue;
        }
        // "contains 2% or less of: salt" / "less than 2% of each of the following: salt"
        if let Some(rest) = after_minor_marker(&p) {
            *minor = true;
            p = rest;
            if p.is_empty() {
                continue;
            }
        }
        let (name, inner) = match p.find('(') {
            Some(i) => {
                let close = p.rfind(')').unwrap_or(p.len());
                let inner = if close > i { p[i + 1..close].to_string() } else { p[i + 1..].to_string() };
                let mut name = p[..i].trim().to_string();
                if close + 1 < p.len() {
                    name.push(' ');
                    name.push_str(p[close + 1..].trim());
                }
                (name, Some(inner))
            }
            None => (p.clone(), None),
        };
        let mut child_minor = *minor;
        let children = inner.filter(|_| level < MAX_DEPTH).map(|t| parse_level(&t, &mut child_minor, level + 1)).unwrap_or_default();
        let name = name.trim().trim_matches(|c: char| c == '*' || c == '†' || c == ':' || c == '-').trim().to_string();
        if name.is_empty() && children.is_empty() {
            continue;
        }
        out.push(Ingredient { name, children, minor: *minor });
    }
    out
}

/// What the allergen words of a "Contains:" line (or Open Food Facts'
/// allergen tags) mean as foods: "milk ingredients" is milk.
fn allergen_food(word: &str) -> Option<&'static str> {
    let w = word.trim().trim_start_matches("en:").replace('-', " ").to_lowercase();
    let w = w.trim();
    allergen_exact(w).or_else(|| {
        let mut words = w.split_whitespace();
        if matches!(words.clone().next(), Some("no" | "zero")) {
            return None;
        }
        words.find_map(allergen_exact)
    })
}

fn allergen_exact(w: &str) -> Option<&'static str> {
    Some(match w {
        "wheat" | "gluten" | "spelt" | "kamut" | "cereals containing gluten" => "wheat flour",
        "barley" => "barley",
        "rye" => "rye",
        "oats" | "oat" => "oat flour",
        "milk" | "dairy" | "milk products" | "lactose" | "whey" | "casein" => "milk solids",
        "egg" | "eggs" => "albumin",
        "soy" | "soya" | "soybean" | "soybeans" | "soy beans" => "soy protein",
        "peanut" | "peanuts" => "peanuts",
        "tree nuts" | "tree nut" | "nuts" | "almond" | "almonds" | "cashew" | "cashews" | "walnut" | "walnuts" | "pecan" | "pecans"
        | "hazelnut" | "hazelnuts" | "pistachio" | "pistachios" | "macadamia" | "brazil nut" | "coconut" => "walnuts",
        "fish" | "anchovy" | "anchovies" | "cod" | "salmon" | "tuna" => "white fish",
        "shellfish" | "crustacean" | "crustaceans" | "crustacean shellfish" | "shrimp" | "prawn" | "crab" | "lobster" | "molluscs"
        | "mollusks" | "mollusc" => "shrimp",
        "sulphites" | "sulfites" | "sulphur dioxide" | "sulfur dioxide" | "sulphur dioxide and sulphites" => "sulfites",
        _ => return None,
    })
}

/// A label as items with estimated amounts (grams for the whole of what
/// was eaten), and the ingredient words that matched nothing.
pub fn label_items(label: &LabelInput) -> (Vec<Item>, Vec<String>) {
    let kb = kb::kb();
    let total_g = label.serving_g.unwrap_or(100.0).max(1.0) * label.servings.max(0.0);
    let mut tree = parse_ingredients(&label.ingredients_text);
    name_caramel_color(&mut tree, false);
    let mut items = Vec::new();
    let mut unknown = Vec::new();
    place(&tree, 1.0, total_g, false, &mut items, &mut unknown);
    for a in &label.allergens {
        if let Some(name) = allergen_food(a) {
            if let Some(f) = kb.lookup_exact(name) {
                if !items.iter().any(|it: &Item| it.food == Some(f)) {
                    items.push(Item { food: Some(f), grams: 0.0, phrase: format!("contains {}", a.trim()), presence_only: true, ..Default::default() });
                }
            }
        }
    }
    (items, unknown)
}

/// "Caramel (color)", "colour (caramel)", "colour: caramel" are the colour,
/// not the sweet, which has milk in it.
fn name_caramel_color(list: &mut [Ingredient], in_color: bool) {
    let is_color = |s: &str| {
        let mut words = s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).peekable();
        words.peek().is_some() && words.all(|w| w.starts_with("color") || w.starts_with("colour") || w.starts_with("e150") || matches!(w, "food" | "added" | "natural"))
    };
    for ing in list {
        let name = ing.name.to_lowercase();
        let rest = name.replacen("caramel", "", 1);
        if rest != name && if rest.trim().is_empty() { in_color || ing.children.iter().any(|c| is_color(&c.name)) } else { is_color(&rest) } {
            ing.name = "caramel color".into();
            ing.children.clear();
        }
        name_caramel_color(&mut ing.children, is_color(&name));
    }
}

fn shares(list: &[Ingredient]) -> Vec<f64> {
    let n_major = list.iter().filter(|i| !i.minor).count();
    let n_minor = list.len() - n_major;
    let minor_each = 0.012;
    let minor_total = (minor_each * n_minor as f64).min(0.3);
    let mut w: Vec<f64> = (0..n_major).map(|i| 0.72f64.powi(i as i32)).collect();
    let sum: f64 = w.iter().sum();
    let major_total = if n_major > 0 { 1.0 - minor_total } else { 0.0 };
    for x in w.iter_mut() {
        *x = *x / sum.max(1e-9) * major_total;
    }
    let mut out = Vec::with_capacity(list.len());
    let mut k = 0;
    for ing in list {
        if ing.minor {
            out.push(if n_major > 0 { minor_total / n_minor as f64 } else { 1.0 / n_minor as f64 });
        } else {
            out.push(w[k]);
            k += 1;
        }
    }
    out
}

fn place(list: &[Ingredient], share: f64, total_g: f64, presence: bool, items: &mut Vec<Item>, unknown: &mut Vec<String>) {
    let kb = kb::kb();
    let sh = shares(list);
    for (ing, s) in list.iter().zip(sh) {
        let my = share * s;
        let toks: Vec<Tok> = kb::tokenize(&ing.name).into_iter().filter(|t| *t != Tok::Sep).collect();
        let found = kb.best_in(&toks).map(|(f, _)| f);
        let child_found = ing.children.iter().any(child_matches);
        match found {
            Some(f) if !kb.food(f).container || !child_found => {
                let food = kb.food(f);
                let cap = food.cap_pct / 100.0;
                let grams = if presence { 0.0 } else { (my.min(cap)) * total_g };
                items.push(Item {
                    food: Some(f),
                    grams,
                    phrase: ing.name.trim().to_string(),
                    presence_only: presence,
                    ..Default::default()
                });
                // What's in its brackets counts for presence (a cheese's
                // "milk" doesn't add lactose; its "enzymes" still flag).
                place(&ing.children, my, total_g, true, items, unknown);
            }
            _ => {
                if ing.children.is_empty() {
                    let w = ing.name.trim();
                    if !w.is_empty() && w.chars().any(|c| c.is_alphabetic()) && w.len() < 60 && !presence {
                        unknown.push(w.to_string());
                    }
                } else {
                    place(&ing.children, my, total_g, presence, items, unknown);
                }
            }
        }
    }
}

fn child_matches(i: &Ingredient) -> bool {
    let kb = kb::kb();
    let toks: Vec<Tok> = kb::tokenize(&i.name).into_iter().filter(|t| *t != Tok::Sep).collect();
    kb.best_in(&toks).is_some() || i.children.iter().any(child_matches)
}

pub fn analyze_label(label: &LabelInput, chosen: &[ChosenCondition]) -> MealAnalysis {
    analyze_label_with(label, chosen, &[])
}

pub fn analyze_label_with(label: &LabelInput, chosen: &[ChosenCondition], meds: &[analyze::TakenMed]) -> MealAnalysis {
    let (items, unknown) = label_items(label);
    let panel = scaled_panel(label);
    let mut a = analyze::score_with(items, unknown, chosen, panel.as_ref(), false, meds);
    if !label.product_name.is_empty() {
        a.title = if label.brand.is_empty() { label.product_name.clone() } else { format!("{} ({})", label.product_name, label.brand) };
    }
    a
}

pub fn scaled_panel(label: &LabelInput) -> Option<NutritionFacts> {
    if label.nutrition.is_empty() {
        return None;
    }
    let k = label.servings.max(0.0);
    let n = &label.nutrition;
    let m = |v: Option<f64>| v.map(|x| x * k);
    Some(NutritionFacts {
        kcal: m(n.kcal),
        carbs_g: m(n.carbs_g),
        sugar_g: m(n.sugar_g),
        added_sugar_g: m(n.added_sugar_g),
        fiber_g: m(n.fiber_g),
        fat_g: m(n.fat_g),
        protein_g: m(n.protein_g),
        sodium_mg: m(n.sodium_mg),
        potassium_mg: m(n.potassium_mg),
        caffeine_mg: m(n.caffeine_mg),
    })
}

// ------------------------------------------------------------------ OCR text

/// What a photo's text says: the ingredients, the nutrition panel, the
/// serving size and the declared allergens.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ParsedLabel {
    pub ingredients_text: String,
    pub nutrition: NutritionFacts,
    pub serving_g: Option<f64>,
    pub allergens: Vec<String>,
    /// Found an ingredient list and/or a nutrition panel.
    pub found_ingredients: bool,
    pub found_nutrition: bool,
}

/// OCR mistakes in numbers: "1Og" → "10g", "O.5" → "0.5", "Omg" → "0mg".
fn fix_ocr_numbers(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let at = |k: usize| chars.get(k).copied().unwrap_or(' ');
    for (i, &c) in chars.iter().enumerate() {
        let prev = out.last().copied().unwrap_or(' ');
        let number_goes_on = |k: usize| at(k).is_ascii_digit() || matches!(at(k), '.' | ',') && at(k + 1).is_ascii_digit();
        // A "g" or "mg" of its own right after it.
        let unit = at(i + 1) == 'g' && !at(i + 2).is_alphabetic() || at(i + 1) == 'm' && at(i + 2) == 'g' && !at(i + 3).is_alphabetic();
        if matches!(c, 'O' | 'o') {
            let zero = if prev.is_ascii_digit() {
                // "10oz" and "5or" are what they say.
                unit || matches!(at(i + 1), 'O' | 'o') || !at(i + 1).is_alphabetic()
            } else {
                !prev.is_alphabetic() && (unit || number_goes_on(i + 1))
            };
            out.push(if zero { '0' } else { c });
        } else if matches!(c, 'l' | 'I') && prev.is_ascii_digit() && at(i + 1).is_ascii_digit() {
            out.push('1');
        } else {
            out.push(c);
        }
    }
    out.into_iter().collect()
}

/// The number starting at `j` of `chars` ("1,200" is a thousand and more,
/// "1,2" one and a bit), and where it ends.
fn read_number(chars: &[char], mut j: usize) -> (Option<f64>, usize) {
    let mut num = String::new();
    while j < chars.len() && (chars[j].is_ascii_digit() || matches!(chars[j], '.' | ',')) {
        if chars[j] == ',' {
            let digits = chars[j + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits != 3 || num.contains('.') || num == "0" {
                num.push('.');
            }
        } else {
            num.push(chars[j]);
        }
        j += 1;
    }
    (num.trim_end_matches('.').parse().ok(), j)
}

/// The unit written at `j`, after any spaces.
fn read_unit(chars: &[char], j: usize) -> String {
    chars[j.min(chars.len())..].iter().skip_while(|c| **c == ' ').take_while(|c| c.is_alphabetic() || **c == 'µ').collect::<String>().to_lowercase()
}

/// Another line of the panel: its number isn't this one's.
const PANEL_WORDS: &[&str] = &[
    "sodium", "protein", "sugar", "fat", "saturate", "trans", "cholesterol", "carb", "fiber", "fibre", "potassium", "calcium", "iron",
    "vitamin", "caffeine", "salt", "calorie", "energy", "include", "added", "dietary",
];

/// The first number after `key` (within a short stretch), and its unit.
/// Keys in the middle of a word, or after one of `not_after` ("saturated"
/// fat), don't count.
fn number_after(text: &str, key: &str, not_after: &[&str]) -> Option<(f64, String)> {
    for (i, _) in text.match_indices(key) {
        let before = text[..i].trim_end();
        let rest = &text[i + key.len()..];
        if text[..i].ends_with(char::is_alphabetic) || rest.starts_with(char::is_alphabetic) || not_after.iter().any(|w| before.ends_with(w)) {
            continue;
        }
        let chars: Vec<char> = rest.chars().take(32).collect();
        let mut j = 0;
        while j < chars.len().min(28) {
            let word_start = chars[j].is_alphabetic() && (j == 0 || !chars[j - 1].is_alphabetic());
            if chars[j].is_ascii_digit() {
                let (v, end) = read_number(&chars, j);
                // "E150d", "B12": not an amount.
                if j > 0 && chars[j - 1].is_alphabetic() {
                    j = end;
                    continue;
                }
                let next = chars[end..].iter().find(|c| **c != ' ');
                if next == Some(&'%') {
                    break; // a daily-value percentage: look for the next mention
                }
                if let Some(v) = v {
                    return Some((v, read_unit(&chars, end)));
                }
                break;
            }
            if word_start {
                let word: String = chars[j..].iter().take_while(|c| c.is_alphabetic()).collect();
                if j > 12 || PANEL_WORDS.iter().any(|w| word.starts_with(w)) {
                    break;
                }
            }
            j += 1;
        }
    }
    None
}

/// Every number with a weight or a volume in a stretch of text, in grams
/// (a millilitre counts as one), the unit's rank first: grams are what's
/// printed for sure, ounces rounded.
fn weights(text: &str) -> Vec<(u8, f64)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut j = 0;
    while j < chars.len() {
        if !chars[j].is_ascii_digit() || j > 0 && chars[j - 1].is_alphabetic() {
            j += 1;
            continue;
        }
        let (v, end) = read_number(&chars, j);
        j = end;
        let Some(v) = v.filter(|v| *v > 0.0) else { continue };
        match read_unit(&chars, end).as_str() {
            "g" | "gram" | "grams" | "gr" => out.push((0, v)),
            "ml" | "milliliters" | "millilitres" => out.push((1, v)),
            "fl" => out.push((2, v * 29.57)),
            "oz" => out.push((3, v * 28.35)),
            _ => {}
        }
    }
    out
}

/// The serving size in grams: "Serving size 1 cup (245g)", "2 cookies 30g",
/// "per 30g serving".
fn serving_size(lower: &str) -> Option<f64> {
    let best = |text: &str| weights(text).into_iter().min_by(|a, b| a.0.cmp(&b.0)).map(|w| w.1).filter(|g| *g < 5000.0);
    for key in ["serving size", "portion size", "size of serving"] {
        for (i, _) in lower.match_indices(key) {
            let window: String = lower[i + key.len()..].chars().take(60).collect();
            // Up to the panel's first line: calories aren't a size.
            let end = ["calories", "amount", "energy", "servings", "total", "nutrition"].iter().filter_map(|w| window.find(w)).min().unwrap_or(window.len());
            if let Some(g) = best(&window[..end]) {
                return Some(g);
            }
        }
    }
    for key in ["serving", "portion"] {
        for (i, _) in lower.match_indices(key) {
            let before: String = lower[..i].chars().rev().take(14).collect::<Vec<_>>().into_iter().rev().collect();
            let after: String = lower[i + key.len()..].chars().take(10).collect();
            // "per 30g serving", "per portion (30g)"
            let near = before.rfind("per").and_then(|p| best(&before[p..])).or_else(|| after.trim_start().starts_with('(').then(|| best(&after)).flatten());
            if near.is_some() {
                return near;
            }
        }
    }
    None
}

fn grams_of(text: &str, keys: &[&str], not_after: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some((v, u)) = number_after(text, k, not_after) {
            return Some(match u.as_str() {
                "mg" => v / 1000.0,
                "kg" => v * 1000.0,
                _ => v,
            });
        }
    }
    None
}

fn mg_of(text: &str, keys: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some((v, u)) = number_after(text, k, &[]) {
            return Some(match u.as_str() {
                "g" => v * 1000.0,
                "mcg" | "µg" | "ug" => v / 1000.0,
                _ => v,
            });
        }
    }
    None
}

pub fn parse_label_text(text: &str) -> ParsedLabel {
    let fixed = fix_ocr_numbers(text);
    let lower = fixed.to_lowercase().replace('\n', " \n ");
    let has_heading = lower.contains("ingredient");
    let (mut ingredients, allergens) = find_ingredients(&fixed);
    let commas = ingredients.matches(',').count();
    if !has_heading && commas < 2 {
        ingredients.clear();
    }
    let ingredients = ingredients.trim().trim_end_matches('.').to_string();
    // The panel is everything but the ingredient list ("salt, E621" isn't 621 of anything).
    let whole = lower;
    let lower = if ingredients.is_empty() {
        whole.clone()
    } else {
        let (start, end) = list_range(&whole);
        format!("{} \n {}", &whole[..start], &whole[end..])
    };

    // With a column for 100 g and one for a serving, the first is what's read.
    let col100 = ["per 100", "/100g", "/100 g", "/100ml", "/100 ml"].iter().filter_map(|k| lower.find(k)).min();
    let col_serving = ["per serving", "amount per", "per portion"].iter().filter_map(|k| lower.find(k)).min();
    let mut serving_g = serving_size(&lower).filter(|g| *g != 100.0 || col100.is_none());
    let per100 = match (col100, col_serving) {
        (Some(a), Some(b)) => a < b,
        (Some(_), None) => true,
        (None, _) => col_serving.is_none() && serving_g.is_none() && lower.contains("100 g"),
    };
    let mut n = NutritionFacts {
        // ("Calories from fat 45" has another line's name before its number.)
        kcal: number_after(&lower, "calories", &[]).map(|v| v.0).or_else(|| {
            // "Energy 1046 kJ / 250 kcal"
            lower.find("kcal").and_then(|i| {
                let before: Vec<char> = lower[..i].trim_end().chars().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect();
                let digits = before.iter().rev().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).count();
                read_number(&before, before.len() - digits).0
            })
        }),
        fat_g: grams_of(&lower, &["total fat", "fat"], &["saturated", "sat", "sat.", "trans", "unsaturated", "monounsaturated", "polyunsaturated", "from"]),
        carbs_g: grams_of(&lower, &["total carbohydrate", "total carbohydrates", "carbohydrates", "carbohydrate", "total carbs", "carbs", "total carb", "carb"], &[]),
        fiber_g: grams_of(&lower, &["dietary fiber", "dietary fibre", "fibre", "fiber"], &["soluble", "insoluble"]),
        sugar_g: grams_of(&lower, &["total sugars", "sugars", "sugar"], &["added"]),
        added_sugar_g: None,
        protein_g: grams_of(&lower, &["protein"], &[]),
        sodium_mg: mg_of(&lower, &["sodium"]),
        potassium_mg: mg_of(&lower, &["potassium"]),
        // Often only in the list, or beside it: "caffeine (160 mg)".
        caffeine_mg: mg_of(&lower, &["caffeine"]).or_else(|| number_after(&whole, "caffeine", &[]).filter(|v| v.1 == "mg").map(|v| v.0)),
    };
    // "Includes 10g Added Sugars", "Added Sugars 10g", or just "10g Added Sugars".
    if let Some(i) = lower.find("added sugar") {
        let before: Vec<char> = lower[..i].chars().rev().take(24).collect::<Vec<_>>().into_iter().rev().collect();
        let text: String = before.iter().collect();
        let number_before = || {
            let k = before.iter().rposition(|c| c.is_ascii_digit())?;
            let digits = before[..=k].iter().rev().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).count();
            read_number(&before, k + 1 - digits).0
        };
        let after = grams_of(&lower, &["added sugars", "added sugar"], &[]);
        n.added_sugar_g = if text.contains("incl") { number_before().or(after) } else { after.or_else(number_before) };
    }
    // EU labels give salt, not sodium.
    if n.sodium_mg.is_none() {
        if let Some(salt) = grams_of(&lower, &["salt"], &[]) {
            n.sodium_mg = Some(salt * 400.0);
        }
    }
    let found_nutrition = n.kcal.is_some() || n.sugar_g.is_some() || n.sodium_mg.is_some() || n.carbs_g.is_some();
    if per100 && found_nutrition {
        if let Some(s) = serving_g {
            let k = s / 100.0;
            let m = |v: &mut Option<f64>| *v = v.map(|x| x * k);
            m(&mut n.kcal);
            m(&mut n.fat_g);
            m(&mut n.carbs_g);
            m(&mut n.fiber_g);
            m(&mut n.sugar_g);
            m(&mut n.added_sugar_g);
            m(&mut n.protein_g);
            m(&mut n.sodium_mg);
            m(&mut n.potassium_mg);
            m(&mut n.caffeine_mg);
        } else {
            serving_g = Some(100.0);
        }
    }
    ParsedLabel {
        found_ingredients: !ingredients.is_empty(),
        ingredients_text: ingredients,
        nutrition: if found_nutrition { n } else { NutritionFacts::default() },
        serving_g,
        allergens,
        found_nutrition,
    }
}

// ------------------------------------------------------------------ Open Food Facts

/// See `barcode_spellings` in lib.rs.
pub fn barcode_spellings(code: &str) -> Vec<String> {
    let mut out = vec![code.to_string()];
    if let Some(a) = upc_e_to_a(code) {
        out.push(format!("0{a}"));
        out.push(a);
    } else if code.len() == 12 {
        // A UPC-A code is an EAN-13 code with a leading zero.
        out.push(format!("0{code}"));
    } else if code.len() == 13 && code.starts_with('0') {
        out.push(code[1..].to_string());
    }
    out
}

/// The 12 digits a short UPC-E code (on small American packs) stands for:
/// 04252614 is 042100005264. None for an EAN-8 code, whose check digit
/// doesn't fit.
fn upc_e_to_a(code: &str) -> Option<String> {
    if code.len() != 8 || !code.bytes().all(|b| b.is_ascii_digit()) || !code.starts_with(['0', '1']) {
        return None;
    }
    let (system, d, check) = (&code[..1], &code[1..7], &code[7..]);
    let body = match &d[5..] {
        "0" | "1" | "2" => format!("{}{}0000{}", &d[..2], &d[5..], &d[2..5]),
        "3" => format!("{}00000{}", &d[..3], &d[3..5]),
        "4" => format!("{}00000{}", &d[..4], &d[4..5]),
        last => format!("{}0000{last}", &d[..5]),
    };
    let a = format!("{system}{body}{check}");
    // Three times the 1st, 3rd, 5th… digits plus the others comes to a round ten.
    let sum: u32 = a.bytes().enumerate().map(|(i, b)| (b - b'0') as u32 * if i % 2 == 0 { 3 } else { 1 }).sum();
    (sum % 10 == 0).then_some(a)
}

/// A product from Open Food Facts' API (v2 product JSON); None if it isn't one.
pub fn parse_off_product(json: &str, barcode: &str, now_ms: i64) -> Option<Product> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    if v.get("status").and_then(|s| s.as_i64()) == Some(0) {
        return None;
    }
    let p = v.get("product")?;
    let s = |k: &str| p.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let name = [s("product_name_en"), s("product_name"), s("generic_name_en"), s("generic_name")].into_iter().find(|x| !x.is_empty()).unwrap_or_default();
    // (Allergens are marked with underscores: "_milk_ powder".)
    let ingredients = [s("ingredients_text_en"), s("ingredients_text")].into_iter().find(|x| !x.is_empty()).unwrap_or_default().replace('_', "");
    let brand = s("brands").split(',').next().unwrap_or("").trim().to_string();
    let tags = |k: &str| -> Vec<String> {
        p.get(k)
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|t| t.as_str()).map(|t| t.trim_start_matches("en:").replace('-', " ")).collect())
            .unwrap_or_default()
    };
    let serving_g = p
        .get("serving_quantity")
        .and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok())))
        .filter(|g| *g > 0.0 && *g < 5000.0);
    let nm = p.get("nutriments");
    let num = |k: &str| -> Option<f64> {
        nm.and_then(|n| n.get(k)).and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok())))
    };
    // Per serving if given, else per 100 g scaled to the serving.
    let get = |base: &str, unit_k: f64| -> Option<f64> {
        if let Some(v) = num(&format!("{base}_serving")) {
            return Some(v * unit_k);
        }
        let v100 = num(&format!("{base}_100g"))?;
        Some(v100 * serving_g.unwrap_or(100.0) / 100.0 * unit_k)
    };
    let nutrition = NutritionFacts {
        kcal: get("energy-kcal", 1.0).or_else(|| get("energy", 1.0 / 4.184)),
        carbs_g: get("carbohydrates", 1.0),
        sugar_g: get("sugars", 1.0),
        added_sugar_g: get("added-sugars", 1.0),
        fiber_g: get("fiber", 1.0),
        fat_g: get("fat", 1.0),
        protein_g: get("proteins", 1.0),
        sodium_mg: get("sodium", 1000.0).or_else(|| get("salt", 400.0)),
        potassium_mg: get("potassium", 1000.0),
        caffeine_mg: get("caffeine", 1000.0),
    };
    let image = [s("image_front_small_url"), s("image_front_url"), s("image_url")].into_iter().find(|x| !x.is_empty()).unwrap_or_default();
    if name.is_empty() && ingredients.is_empty() {
        return None;
    }
    Some(Product {
        barcode: barcode.to_string(),
        name,
        brand,
        ingredients_text: ingredients,
        nutrition,
        serving_g,
        serving_label: s("serving_size"),
        allergens: tags("allergens_tags"),
        traces: tags("traces_tags"),
        labels: tags("labels_tags"),
        image_url: image,
        fetched_at_ms: now_ms,
    })
}

pub fn label_from_product(p: &Product, servings: f64) -> LabelInput {
    LabelInput {
        product_name: p.name.clone(),
        brand: p.brand.clone(),
        barcode: p.barcode.clone(),
        ingredients_text: p.ingredients_text.clone(),
        nutrition: p.nutrition.clone(),
        serving_g: p.serving_g,
        servings,
        allergens: p.allergens.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cond(ids: &[&str]) -> Vec<ChosenCondition> {
        ids.iter().map(|id| ChosenCondition { id: id.to_string(), strictness: Strictness::Standard }).collect()
    }

    #[test]
    fn nested_lists() {
        let t = parse_ingredients("Enriched flour (wheat flour, niacin, reduced iron), sugar, contains 2% or less of: salt, yeast extract, spices.");
        assert_eq!(t.len(), 5);
        assert_eq!(t[0].name, "Enriched flour");
        assert_eq!(t[0].children.len(), 3);
        assert!(!t[1].minor);
        assert!(t[2].minor && t[2].name == "salt");
        assert!(t[4].minor);
    }

    #[test]
    fn soup_label_finds_hidden_msg() {
        let label = LabelInput {
            product_name: "Chicken noodle soup".into(),
            ingredients_text: "Chicken stock, enriched egg noodles (wheat flour, egg, niacin), chicken meat, carrots, celery, contains less than 2% of: salt, modified food starch, monosodium glutamate, yeast extract, onion powder, natural flavoring, disodium inosinate".into(),
            serving_g: Some(245.0),
            servings: 1.0,
            nutrition: NutritionFacts { sodium_mg: Some(890.0), sugar_g: Some(1.0), ..Default::default() },
            ..Default::default()
        };
        let a = analyze_label(&label, &cond(&["headache", "gluten_free", "low_fodmap"]));
        let h = a.scores.iter().find(|s| s.id == "headache").unwrap();
        assert!(h.score >= 6, "{:?}", h);
        assert!(a.scores.iter().find(|s| s.id == "gluten_free").unwrap().score == 10);
        assert!(a.hidden.iter().any(|f| f.ingredient.contains("yeast extract")), "{:?}", a.hidden);
        assert!((a.totals.sodium_mg - 890.0).abs() < 1.0);
        assert!(a.unrecognized.iter().all(|u| !u.contains("yeast")), "{:?}", a.unrecognized);
    }

    #[test]
    fn cheese_in_brackets_doesnt_add_lactose() {
        let label = LabelInput {
            ingredients_text: "cheddar cheese (pasteurized milk, cheese culture, salt, enzymes), annatto".into(),
            serving_g: Some(28.0),
            servings: 1.0,
            ..Default::default()
        };
        let a = analyze_label(&label, &cond(&["lactose", "vegetarian"]));
        assert!(a.scores.iter().find(|s| s.id == "lactose").unwrap().score <= 2);
        assert!(a.scores.iter().find(|s| s.id == "vegetarian").unwrap().score >= 2, "enzymes may be rennet");
    }

    #[test]
    fn malt_in_cereal_is_gluten() {
        let label = LabelInput {
            ingredients_text: "Milled corn, sugar, contains 2% or less of malt flavor, salt".into(),
            serving_g: Some(28.0),
            servings: 1.0,
            ..Default::default()
        };
        let a = analyze_label(&label, &cond(&["gluten_free"]));
        assert_eq!(a.scores[0].score, 10);
    }

    #[test]
    fn contains_line_allergens() {
        let (list, allergens) = find_ingredients("INGREDIENTS: Sugar, cocoa butter, soy lecithin. CONTAINS: MILK, SOY. May contain peanuts.");
        assert_eq!(list.trim().trim_end_matches('.'), "sugar, cocoa butter, soy lecithin");
        assert_eq!(allergens, vec!["milk", "soy"]);
    }

    /// A cola's caramel is a colour; the sweet is made with milk, unless its
    /// brackets say what it's made of.
    #[test]
    fn caramel_color_is_not_caramel() {
        let dairy = |text: &str| {
            let label = LabelInput { ingredients_text: text.into(), servings: 1.0, ..Default::default() };
            let chosen = [ChosenCondition { id: "dairy_free".into(), strictness: crate::model::Strictness::Standard }];
            analyze_label(&label, &chosen).scores[0].score
        };
        for color in [
            "water, sugar, caramel color, caffeine", "water, sugar, caramel (color), salt", "water, sugar, Colour (Caramel E150d), acid", "water, sugar, colour: caramel, acid",
            "water, sugar, color (caramel, beta carotene)", "water, sugar, caramel (E150d)", "water, sugar, Caramel Colour (E150d)", "water, sugar, plain caramel",
        ] {
            assert_eq!(dairy(color), 1, "{color}");
        }
        assert_eq!(dairy("sugar, caramel, salt"), 10);
        assert!(dairy("sugar, caramel (sugar, corn syrup, butter), salt") >= 8);
        assert_eq!(dairy("sugar, caramel (sugar, coconut oil), salt"), 1);
    }

    /// An ingredient list as "name", "minor*", "name[children]".
    fn tree(text: &str) -> Vec<String> {
        fn show(i: &Ingredient) -> String {
            let inner: Vec<String> = i.children.iter().map(show).collect();
            format!("{}{}{}", i.name, if i.minor { "*" } else { "" }, if inner.is_empty() { String::new() } else { format!("[{}]", inner.join(" ")) })
        }
        parse_ingredients(&find_ingredients(text).0).iter().map(show).collect()
    }

    #[test]
    fn the_right_ingredients_heading() {
        assert_eq!(tree("Our ingredients are simple.\nINGREDIENTS: WHEAT, SALT"), ["wheat", "salt"]);
        assert_eq!(tree("Made with real ingredients\nIngredients\nwheat, salt"), ["wheat", "salt"]);
        assert_eq!(tree("Crust ingredients: wheat, oil. Filling ingredients: apple, sugar"), ["wheat", "oil", "filling", "apple", "sugar"]);
    }

    #[test]
    fn contains_in_and_after_the_list() {
        assert_eq!(tree("Ingredients: chocolate (contains milk), almonds, sugar. Contains milk."), ["chocolate[contains milk]", "almonds", "sugar"]);
        // "Contains 2% or less of" goes on; "contains wheat" after it is the end.
        assert_eq!(tree("Ingredients: sugar, wheat flour. Contains 2% or less of salt, soy lecithin. Contains wheat, soy."), ["sugar", "wheat flour", "salt*", "soy lecithin*"]);
        assert_eq!(tree("INGREDIENTS: OATS, NUTRITIONAL YEAST, SALT. NUTRITION FACTS CALORIES 100"), ["oats", "nutritional yeast", "salt"]);
        let allergens = |t: &str| find_ingredients(t).1;
        assert_eq!(allergens("INGREDIENTS: CORN. CONTAINS: WHEAT, MILK,\nSOY, EGGS.\nDistributed by X, Y"), ["wheat", "milk", "soy", "eggs"]);
        assert_eq!(allergens("INGREDIENTS: CORN. CONTAINS WHEAT, MILK\nAND SOY\nACME FOODS, OHIO"), ["wheat", "milk", "soy"]);
        assert_eq!(allergens("Corn. Contains tree nuts (almonds, cashews) and fish (cod). Sealed for freshness"), ["tree nuts", "almonds", "cashews", "fish", "cod"]);
        assert_eq!(allergens("Chocolate (contains milk), rice"), ["milk"]);
        assert_eq!(allergens("Contains milk, may contain nuts"), ["milk"]);
        assert_eq!(allergen_food("milk ingredients"), Some("milk solids"));
        assert_eq!(allergen_food("no milk"), None);
        assert_eq!(allergen_food("bioengineered food"), None);
    }

    #[test]
    fn amounts_in_an_ingredient_list() {
        assert_eq!(parse_ingredients("CORN, CONTAINS LESS THAN 2% OF: SALT, SUGAR").iter().map(|i| (i.name.as_str(), i.minor)).collect::<Vec<_>>(), [("CORN", false), ("SALT", true), ("SUGAR", true)]);
        assert_eq!(tree("Ingredients: corn, less than 2% salt"), ["corn", "salt*"]);
        assert_eq!(tree("Ingredients: corn, less than 2% of each of the following: annatto (color: e160b), salt"), ["corn", "annatto*[color: e160b*]", "salt*"]);
        assert_eq!(tree("Ingredients: corn, salt (less than 2%), sugar"), ["corn", "salt", "sugar"]);
        assert_eq!(tree("Ingredients: tomato 12.5%, milk 0,5%, yellow no. 5"), ["tomato 12.5%", "milk 0,5%", "yellow no. 5"]);
        assert_eq!(tree("Ingredients: rice), corn (salt, oil), sugar"), ["rice)", "corn[salt oil]", "sugar"]);
        // Nesting no label has mustn't take the app down.
        assert_eq!(parse_ingredients(&"a(".repeat(100_000)).len(), 1);
    }

    #[test]
    fn the_list_isnt_the_panel() {
        let p = parse_label_text("INGREDIENTS: sugar, E150d, salt, E621, water, caffeine (160 mg)");
        assert!(p.nutrition.sodium_mg.is_none() && p.nutrition.sugar_g.is_none() && !p.found_nutrition, "{:?}", p.nutrition);
        let p = parse_label_text("INGREDIENTS: salt, E621, water.\nCalories 90\nSodium 1,200mg 52%\nTotal Fat Og 0%\nProtein 2Og");
        assert_eq!((p.nutrition.kcal, p.nutrition.sodium_mg, p.nutrition.fat_g, p.nutrition.protein_g), (Some(90.0), Some(1200.0), Some(0.0), Some(20.0)));
        assert_eq!(p.ingredients_text, "salt, e621, water");
    }

    #[test]
    fn serving_sizes() {
        for (text, g) in [
            ("Serving size 2 cookies 30g\nCalories 150", Some(30.0)),
            ("Serving size 30g (2 tbsp)\nCalories 150", Some(30.0)),
            ("Serving size (1 oz/28g)\nCalories 150", Some(28.0)),
            ("Serving size 2oz (56g)\nCalories 150", Some(56.0)),
            ("Serving size 1 bottle (591 mL)\nCalories 150", Some(591.0)),
            ("Serving size 2 oz\nCalories 150", Some(56.7)),
            // A cup of what? Not one gram.
            ("Serving size 1 cup\nCalories 150", None),
        ] {
            assert_eq!(parse_label_text(text).serving_g, g, "{text}");
        }
    }

    #[test]
    fn panel_lines_keep_to_their_own_numbers() {
        let p = parse_label_text("Serving size 1 cup (240g)\nCalories from Fat 45\nCalories 120\nSaturated Fat 1g\nTotal Fat 5g\nTotal Sugars 6g Added Sugars 4g\nTotal Carb. 20g\nProtein\nSodium 1OOmg");
        let n = p.nutrition;
        assert_eq!((n.kcal, n.fat_g, n.sugar_g, n.added_sugar_g), (Some(120.0), Some(5.0), Some(6.0), Some(4.0)));
        assert_eq!((n.carbs_g, n.protein_g, n.sodium_mg), (Some(20.0), None, Some(100.0)));
        assert_eq!(parse_label_text("Calories 90\nTotal Sugars 6g\n4g Added Sugars 8%").nutrition.added_sugar_g, Some(4.0));
    }

    #[test]
    fn a_column_for_100_g_and_one_for_a_serving() {
        let p = parse_label_text("Typical values per 100g per 30g serving\nEnergy 1500kJ 450kJ\nFat 10g 3g\nCarbohydrate 60g 18g\nSalt 1,2g 0,36g");
        assert_eq!(p.serving_g, Some(30.0));
        assert_eq!(p.nutrition.fat_g.map(|g| (g * 10.0).round() / 10.0), Some(3.0));
        assert_eq!(p.nutrition.sodium_mg.map(f64::round), Some(144.0));
    }

    #[test]
    fn nutrition_panel_from_ocr() {
        let p = parse_label_text(
            "Nutrition Facts\n2 servings per container\nServing size 1 cup (245g)\nAmount per serving\nCalories 120\nTotal Fat 3g 4%\nSodium 89Omg 39%\nTotal Carbohydrate 18g 7%\nDietary Fiber 2g\nTotal Sugars 6g\nIncludes 4g Added Sugars 8%\nProtein 5g\nINGREDIENTS: WATER, TOMATO PASTE, SUGAR, SALT, YEAST EXTRACT.",
        );
        assert_eq!(p.serving_g, Some(245.0));
        assert_eq!(p.nutrition.kcal, Some(120.0));
        assert_eq!(p.nutrition.sodium_mg, Some(890.0));
        assert_eq!(p.nutrition.sugar_g, Some(6.0));
        assert_eq!(p.nutrition.added_sugar_g, Some(4.0));
        assert_eq!(p.nutrition.fiber_g, Some(2.0));
        assert!(p.ingredients_text.contains("yeast extract"));
    }

    #[test]
    fn eu_salt() {
        let p = parse_label_text("Typical values per 100g: Energy 1046kJ/250kcal, Fat 10g, Carbohydrate 30g, of which sugars 12g, Protein 5g, Salt 1.2g");
        assert_eq!(p.nutrition.sodium_mg, Some(480.0));
        assert_eq!(p.serving_g, Some(100.0));
        assert_eq!(p.nutrition.kcal, Some(250.0));
    }

    #[test]
    fn open_food_facts() {
        let json = r#"{"status":1,"product":{"product_name":"Tomato Soup","brands":"Acme, Big Co","ingredients_text":"Water, tomato puree, sugar, salt","serving_quantity":245,"serving_size":"1 cup (245 g)","nutriments":{"energy-kcal_100g":40,"sugars_100g":5,"sodium_100g":0.3},"allergens_tags":["en:milk"]}}"#;
        let p = parse_off_product(json, "123", 0).unwrap();
        assert_eq!(p.name, "Tomato Soup");
        assert_eq!(p.brand, "Acme");
        assert!((p.nutrition.sodium_mg.unwrap() - 735.0).abs() < 0.1);
        assert!((p.nutrition.kcal.unwrap() - 98.0).abs() < 0.1);
        assert_eq!(p.allergens, vec!["milk"]);
        assert!(parse_off_product(r#"{"status":0}"#, "1", 0).is_none());
    }

    #[test]
    fn barcodes_by_their_other_names() {
        // The standard's own example, and one of each kind of ending.
        assert_eq!(barcode_spellings("04252614"), ["04252614", "0042100005264", "042100005264"]);
        assert_eq!(upc_e_to_a("01234532").as_deref(), None);
        assert_eq!(upc_e_to_a("01234565").as_deref(), Some("012345000065"));
        // An EAN-8 code, a UPC-A and an EAN-13.
        assert_eq!(barcode_spellings("96385074"), ["96385074"]);
        assert_eq!(barcode_spellings("049000028911"), ["049000028911", "0049000028911"]);
        assert_eq!(barcode_spellings("0049000028911"), ["0049000028911", "049000028911"]);
        assert_eq!(barcode_spellings("5449000000996"), ["5449000000996"]);
    }
}
