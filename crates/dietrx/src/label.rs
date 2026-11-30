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

const STOP_AT: &[&str] = &[
    "contains:", "contains ", "allergens:", "allergen information", "allergy advice", "may contain", "manufactured in",
    "manufactured on", "produced in", "processed in", "made in a facility", "made on shared", "packed in a facility",
    "nutrition facts", "nutrition information", "distributed by", "storage:", "store in", "keep refrigerated", "best before",
    "warning:", "directions:", "serving suggestion",
];

/// The ingredient list in a block of label text, and its "Contains:" allergens.
pub fn find_ingredients(text: &str) -> (String, Vec<String>) {
    let lower = text.to_lowercase();
    // Start after the (last) "ingredients" heading, if there is one.
    let start = ["ingredients:", "ingredients :", "ingredients", "ingrédients", "ingredient:"]
        .iter()
        .filter_map(|k| lower.find(k).map(|i| i + k.len()))
        .min()
        .unwrap_or(0);
    let body = &lower[start..];
    let body = body.trim_start_matches([':', ' ', '\n', '-', '.']);
    let mut end = body.len();
    for s in STOP_AT {
        if let Some(i) = body.find(s) {
            // "contains 2% or less of" is part of the list.
            if s.starts_with("contains") {
                let after = &body[i + s.len()..];
                let after = after.trim_start_matches([':', ' ']);
                if after.starts_with(|c: char| c.is_ascii_digit()) || after.starts_with("less") || after.starts_with("one or more") {
                    continue;
                }
            }
            end = end.min(i);
        }
    }
    let list = body[..end].to_string();
    let allergens = contains_line(&lower);
    (list, allergens)
}

/// "Contains: wheat, milk and soy." → ["wheat", "milk", "soy"]
fn contains_line(lower: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = lower[from..].find("contains") {
        let at = from + i + "contains".len();
        from = at;
        let rest = lower[at..].trim_start_matches([':', ' ']);
        if rest.starts_with(|c: char| c.is_ascii_digit()) || rest.starts_with("less") || rest.starts_with("one or more") {
            continue;
        }
        // "may contain" is about traces: not counted.
        if lower[..at].trim_end_matches("contains").trim_end().ends_with("may") {
            continue;
        }
        let line: String = rest.chars().take_while(|c| *c != '.' && *c != '\n').collect();
        for part in line.split([',', ';', '&']).flat_map(|p| p.split(" and ")) {
            let w = part.trim().trim_matches(|c: char| !c.is_alphanumeric() && c != ' ').to_string();
            if !w.is_empty() && w.len() < 30 {
                out.push(w);
            }
        }
    }
    out
}

fn is_minor_marker(s: &str) -> bool {
    let s = s.trim();
    (s.contains("2%") || s.contains("2 %") || s.contains("less than") || s.contains("or less")) && (s.contains("contain") || s.contains("less"))
}

/// An ingredient list as a tree: "enriched flour (wheat flour, niacin), sugar".
pub fn parse_ingredients(list: &str) -> Vec<Ingredient> {
    // OCR line breaks: "hydro-\nlyzed" is one word; other breaks are spaces.
    let s = list.replace("-\n", "").replace('\n', " ").replace(['[', '{'], "(").replace([']', '}'], ")");
    let s = s.replace(" and/or ", ", ").replace("and/or", ",");
    let mut minor = false;
    parse_level(&s, &mut minor)
}

fn parse_level(s: &str, minor: &mut bool) -> Vec<Ingredient> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    let mut parts: Vec<String> = Vec::new();
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth -= 1;
                cur.push(c);
            }
            ',' | ';' if depth <= 0 => parts.push(std::mem::take(&mut cur)),
            '.' if depth <= 0 => parts.push(std::mem::take(&mut cur)),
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
        if is_minor_marker(&p) {
            *minor = true;
            if let Some(i) = p.rfind([':']) {
                p = p[i + 1..].trim().to_string();
            } else if let Some(i) = p.rfind(" of ") {
                p = p[i + 4..].trim().to_string();
            } else {
                continue;
            }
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
        let children = inner.map(|t| parse_level(&t, &mut child_minor)).unwrap_or_default();
        let name = name.trim().trim_matches(|c: char| c == '*' || c == '†' || c == ':' || c == '-').trim().to_string();
        if name.is_empty() && children.is_empty() {
            continue;
        }
        out.push(Ingredient { name, children, minor: *minor });
    }
    out
}

/// What the allergen words of a "Contains:" line (or Open Food Facts'
/// allergen tags) mean as foods.
fn allergen_food(word: &str) -> Option<&'static str> {
    let w = word.trim().trim_start_matches("en:").replace('-', " ");
    let w = w.as_str();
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
    let tree = parse_ingredients(&label.ingredients_text);
    let mut items = Vec::new();
    let mut unknown = Vec::new();
    place(&tree, 1.0, total_g, false, &mut items, &mut unknown);
    for a in &label.allergens {
        if let Some(name) = allergen_food(a) {
            if let Some(f) = kb.lookup_exact(name) {
                if !items.iter().any(|it: &Item| it.food == Some(f)) {
                    items.push(Item { food: Some(f), grams: 0.0, phrase: format!("contains {}", a.trim()), amount: String::new(), presence_only: true });
                }
            }
        }
    }
    (items, unknown)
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
            out.push(if n_major > 0 { minor_each } else { 1.0 / n_minor as f64 });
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
        let child_found = ing.children.iter().any(|c| child_matches(c));
        match found {
            Some(f) if !kb.food(f).container || !child_found => {
                let food = kb.food(f);
                let cap = food.cap_pct / 100.0;
                let grams = if presence { 0.0 } else { (my.min(cap)) * total_g };
                items.push(Item {
                    food: Some(f),
                    grams,
                    phrase: ing.name.trim().to_string(),
                    amount: String::new(),
                    presence_only: presence,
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

/// OCR mistakes in numbers: "1Og" → "10g", "O.5" → "0.5".
fn fix_ocr_numbers(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        let prev_digit = i > 0 && chars[i - 1].is_ascii_digit();
        let next_digit = chars.get(i + 1).is_some_and(|n| n.is_ascii_digit() || *n == '.');
        let next_unit = chars.get(i + 1).is_some_and(|n| *n == 'g' || *n == 'm');
        if (c == 'O' || c == 'o') && (prev_digit || next_digit) && (prev_digit || chars.get(i.wrapping_sub(1)).is_none_or(|p| !p.is_alphabetic())) && (next_digit || next_unit || prev_digit) {
            out.push('0');
        } else if (c == 'l' || c == 'I') && prev_digit && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()) {
            out.push('1');
        } else {
            out.push(c);
        }
    }
    out
}

/// The first number after `key` (within a short stretch), and its unit.
fn number_after(text: &str, key: &str) -> Option<(f64, String)> {
    let mut from = 0;
    while let Some(i) = text[from..].find(key) {
        let at = from + i + key.len();
        from = at;
        let window: String = text[at..].chars().take(28).collect();
        // Skip "% daily value" style numbers that come before a unit-less percent.
        let chars: Vec<char> = window.chars().collect();
        let mut j = 0;
        while j < chars.len() {
            if chars[j].is_ascii_digit() || (chars[j] == '<' && chars.get(j + 1).is_some_and(|c| c.is_ascii_digit())) {
                let mut num = String::new();
                if chars[j] == '<' {
                    j += 1;
                }
                while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '.' || chars[j] == ',') {
                    num.push(if chars[j] == ',' { '.' } else { chars[j] });
                    j += 1;
                }
                while j < chars.len() && chars[j] == ' ' {
                    j += 1;
                }
                let unit: String = chars[j..].iter().take_while(|c| c.is_alphabetic() || **c == 'µ').collect();
                if chars.get(j) == Some(&'%') {
                    break; // a daily-value percentage: look for the next mention
                }
                if let Ok(v) = num.trim_end_matches('.').parse::<f64>() {
                    return Some((v, unit.to_lowercase()));
                }
                break;
            }
            // Another nutrient's name means this one had no number.
            if chars[j].is_alphabetic() && j > 12 {
                break;
            }
            j += 1;
        }
    }
    None
}

fn grams_of(text: &str, keys: &[&str]) -> Option<f64> {
    for k in keys {
        if let Some((v, u)) = number_after(text, k) {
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
        if let Some((v, u)) = number_after(text, k) {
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
    // A label photo often catches the panel too: keep only up to the panel.
    if let Some(i) = ingredients.find("nutrition") {
        ingredients.truncate(i);
    }
    let ingredients = ingredients.trim().trim_end_matches('.').to_string();

    let per100 = (lower.contains("per 100") || lower.contains("/100g") || lower.contains("100 g")) && !lower.contains("per serving") && !lower.contains("amount per");
    let mut serving_g = None;
    if let Some(i) = lower.find("serving size") {
        let window: String = lower[i..].chars().take(60).collect();
        // "Serving size 1 cup (245g)": the grams in brackets win.
        if let Some(open) = window.find('(') {
            serving_g = grams_of(&window[open..], &["("]);
        }
        if serving_g.is_none() {
            serving_g = grams_of(&window, &["serving size"]);
        }
    }
    let mut n = NutritionFacts {
        kcal: number_after(&lower, "calories").map(|v| v.0).or_else(|| {
            // "Energy 1046 kJ / 250 kcal"
            lower.find("kcal").and_then(|i| {
                let before: String = lower[..i].chars().rev().take(8).collect::<String>().chars().rev().collect();
                before.trim().split(|c: char| !c.is_ascii_digit() && c != '.').filter(|s| !s.is_empty()).last().and_then(|s| s.parse().ok())
            })
        }),
        fat_g: grams_of(&lower, &["total fat", "fat"]),
        carbs_g: grams_of(&lower, &["total carbohydrate", "carbohydrates", "carbohydrate", "total carbs", "carbs"]),
        fiber_g: grams_of(&lower, &["dietary fiber", "dietary fibre", "fibre", "fiber"]),
        sugar_g: grams_of(&lower, &["total sugars", "sugars", "sugar"]),
        added_sugar_g: None,
        protein_g: grams_of(&lower, &["protein"]),
        sodium_mg: mg_of(&lower, &["sodium"]),
        potassium_mg: mg_of(&lower, &["potassium"]),
        caffeine_mg: mg_of(&lower, &["caffeine"]),
    };
    // "Includes 10g Added Sugars"
    if let Some(i) = lower.find("added sugar") {
        let before: String = lower[..i].chars().rev().take(24).collect::<String>().chars().rev().collect();
        let num: String = before
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .filter(|s| !s.is_empty())
            .last()
            .unwrap_or("")
            .to_string();
        n.added_sugar_g = num.parse().ok().or_else(|| grams_of(&lower, &["added sugars", "added sugar"]));
    }
    // EU labels give salt, not sodium.
    if n.sodium_mg.is_none() {
        if let Some(salt) = grams_of(&lower, &["salt"]) {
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

/// A product from Open Food Facts' API (v2 product JSON); None if it isn't one.
pub fn parse_off_product(json: &str, barcode: &str, now_ms: i64) -> Option<Product> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    if v.get("status").and_then(|s| s.as_i64()) == Some(0) {
        return None;
    }
    let p = v.get("product")?;
    let s = |k: &str| p.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let name = [s("product_name_en"), s("product_name"), s("generic_name_en"), s("generic_name")].into_iter().find(|x| !x.is_empty()).unwrap_or_default();
    let ingredients = [s("ingredients_text_en"), s("ingredients_text")].into_iter().find(|x| !x.is_empty()).unwrap_or_default();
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
}
