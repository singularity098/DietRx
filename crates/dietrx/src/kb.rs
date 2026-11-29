//! The food knowledge base (`data/foods.txt`, built into the library) and
//! the matching of words to foods.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::triggers::{self, Comp, T};

const FOODS_TXT: &str = include_str!("../data/foods.txt");

#[derive(Debug, Clone)]
pub struct Food {
    pub name: String,
    pub aliases: Vec<String>,
    /// Units and their grams; the first is the default serving.
    pub units: Vec<(String, f64)>,
    /// Per default serving.
    pub comp: Comp,
    /// Glycemic index (0: not given).
    pub gi: f64,
    /// The most this can be of a packaged food, in percent.
    pub cap_pct: f64,
    /// A recipe's parts: (food, grams).
    pub recipe: Vec<(usize, f64)>,
    pub swap: Option<String>,
    pub note: Option<String>,
    pub hidden: Option<String>,
    /// A label wrapper for what's in its brackets ("seasoning (…)").
    pub container: bool,
}

impl Food {
    pub fn serving_g(&self) -> f64 {
        self.units.first().map(|u| u.1).unwrap_or(100.0)
    }
    pub fn serving_unit(&self) -> &str {
        self.units.first().map(|u| u.0.as_str()).unwrap_or("serving")
    }
    pub fn unit_g(&self, unit: &str) -> Option<f64> {
        self.units.iter().find(|u| u.0 == unit).map(|u| u.1)
    }
    /// The composition of this many grams.
    pub fn comp_for(&self, grams: f64) -> Comp {
        self.comp.scaled(grams / self.serving_g())
    }
    /// The glycemic index to use: as given, or a middling 55.
    pub fn gi_or_default(&self) -> f64 {
        if self.gi > 0.0 {
            self.gi
        } else {
            55.0
        }
    }
}

pub struct Kb {
    pub foods: Vec<Food>,
    /// First token → (alias tokens, food), longest first.
    index: HashMap<String, Vec<(Vec<String>, usize)>>,
}

static KB: OnceLock<Kb> = OnceLock::new();

pub fn kb() -> &'static Kb {
    KB.get_or_init(|| Kb::parse(FOODS_TXT).unwrap_or_else(|e| panic!("foods.txt: {e}")))
}

// ------------------------------------------------------------------ words

/// Letters with accents, as plain letters (enough for food names).
fn plain(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ạ' | 'ắ' | 'ầ' | 'ă' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'ệ' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ơ' | 'ớ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'ư' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        _ => c,
    }
}

/// The singular of a word, roughly: both the text and the aliases go through
/// this, so it only has to be consistent, not correct.
pub fn singular(w: &str) -> String {
    let n = w.len();
    if n <= 3 || w.chars().any(|c| c.is_ascii_digit()) {
        return w.to_string();
    }
    if w.ends_with("ies") && n > 4 {
        return format!("{}y", &w[..n - 3]);
    }
    if w.ends_with("oes") {
        return w[..n - 2].to_string();
    }
    if w.ends_with("ches") || w.ends_with("shes") || w.ends_with("xes") || w.ends_with("sses") {
        return w[..n - 2].to_string();
    }
    if w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is") {
        return w[..n - 1].to_string();
    }
    w.to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// A word as matched (lower case, singular) and as written.
    Word(String, String),
    /// A comma, semicolon, full stop, line break or plus.
    Sep,
}

impl Tok {
    pub fn word(&self) -> Option<&str> {
        match self {
            Tok::Word(w, _) => Some(w),
            Tok::Sep => None,
        }
    }
    pub fn raw(&self) -> Option<&str> {
        match self {
            Tok::Word(_, r) => Some(r),
            Tok::Sep => None,
        }
    }
}

/// Text as words (lower case, singular, numbers kept whole: "1.5", "1/2")
/// and separators.
pub fn tokenize(text: &str) -> Vec<Tok> {
    // The text as matched (lower case, plain letters), and for each of
    // its characters the one it was written as.
    let mut s: Vec<char> = Vec::with_capacity(text.len() + 8);
    let mut orig: Vec<char> = Vec::with_capacity(text.len() + 8);
    for c in text.chars() {
        let rep = match c {
            '&' => Some(" and "),
            '½' => Some(" 1/2 "),
            '¼' => Some(" 1/4 "),
            '¾' => Some(" 3/4 "),
            '⅓' => Some(" 1/3 "),
            '⅔' => Some(" 2/3 "),
            _ => None,
        };
        if let Some(r) = rep {
            for x in r.chars() {
                s.push(x);
                orig.push(x);
            }
        } else if matches!(c, '\'' | '’' | '‘' | '`') {
            continue;
        } else {
            for l in c.to_lowercase() {
                s.push(plain(l));
                orig.push(c);
            }
        }
    }
    let chars = s;
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut cur_raw = String::new();
    let flush = |cur: &mut String, cur_raw: &mut String, out: &mut Vec<Tok>| {
        if !cur.is_empty() {
            let w = std::mem::take(cur);
            let raw = std::mem::take(cur_raw);
            let w = w.trim_matches(|c| c == '.' || c == '/').to_string();
            if !w.is_empty() {
                out.push(Tok::Word(singular(&w), raw.trim_matches(|c| c == '.' || c == '/').to_string()));
            }
        }
        cur_raw.clear();
    };
    for (i, &c) in chars.iter().enumerate() {
        let digit_around = |j: isize| -> bool {
            let k = i as isize + j;
            k >= 0 && (k as usize) < chars.len() && chars[k as usize].is_ascii_digit()
        };
        if c.is_alphanumeric() {
            // "2x" and "x2" are counts: keep the number apart from the x.
            if c == 'x' && (digit_around(-1) || digit_around(1)) && !cur.chars().any(|c| c.is_alphabetic()) {
                flush(&mut cur, &mut cur_raw, &mut out);
                out.push(Tok::Word("x".into(), "x".into()));
                continue;
            }
            if let Some(l) = cur.chars().last() {
                // "100g" is a number and a unit; "e621" stays whole.
                let enumber = cur.starts_with('e') && cur[1..].chars().all(|d| d.is_ascii_digit());
                if (l.is_alphabetic() && c.is_ascii_digit() && cur != "e") || (l.is_ascii_digit() && c.is_alphabetic() && !enumber) {
                    flush(&mut cur, &mut cur_raw, &mut out);
                }
            }
            cur.push(c);
            cur_raw.push(orig[i]);
        } else if (c == '.' || c == '/') && digit_around(-1) && digit_around(1) {
            cur.push(c);
            cur_raw.push(c);
        } else if c == ',' || c == ';' || c == '\n' || c == '+' || c == '|' || (c == '.' && !digit_around(1)) {
            flush(&mut cur, &mut cur_raw, &mut out);
            if out.last() != Some(&Tok::Sep) {
                out.push(Tok::Sep);
            }
        } else {
            flush(&mut cur, &mut cur_raw, &mut out);
        }
    }
    flush(&mut cur, &mut cur_raw, &mut out);
    while out.first() == Some(&Tok::Sep) {
        out.remove(0);
    }
    while out.last() == Some(&Tok::Sep) {
        out.pop();
    }
    out
}

/// Just the words of a phrase.
pub fn words(text: &str) -> Vec<String> {
    tokenize(text).into_iter().filter_map(|t| t.word().map(str::to_string)).collect()
}

// ------------------------------------------------------------------ parsing

fn parse_line(line: &str, n: usize) -> Result<(Food, Option<String>), String> {
    let parts: Vec<&str> = line.split('|').map(str::trim).collect();
    if parts.len() < 4 {
        return Err(format!("line {n}: needs at least 4 fields"));
    }
    let name = parts[0].to_string();
    let aliases: Vec<String> = parts[1].split(',').map(str::trim).filter(|a| !a.is_empty()).map(str::to_string).collect();
    let mut units = Vec::new();
    let mut cap_pct = 100.0;
    for u in parts[2].split_whitespace() {
        let (k, v) = u.split_once('=').ok_or(format!("line {n}: unit {u}"))?;
        let g: f64 = v.parse().map_err(|_| format!("line {n}: unit {u}"))?;
        if k == "cap" {
            cap_pct = g;
        } else {
            units.push((k.to_string(), g));
        }
    }
    if units.is_empty() {
        return Err(format!("line {n}: no units"));
    }
    let mut comp = Comp::default();
    let mut gi = 0.0;
    let mut recipe_text = None;
    let c = parts[3];
    if let Some(r) = c.strip_prefix('=') {
        recipe_text = Some(r.trim().to_string());
    } else {
        for kv in c.split_whitespace() {
            let (k, v) = kv.split_once('=').ok_or(format!("line {n}: {kv}"))?;
            let x: f64 = v.parse().map_err(|_| format!("line {n}: {kv}"))?;
            match k {
                "gi" => gi = x,
                "cap" => cap_pct = x,
                _ => {
                    let t = triggers::by_key(k).ok_or(format!("line {n}: unknown key {k}"))?;
                    comp.set(t, x);
                }
            }
        }
    }
    if recipe_text.is_none() {
        estimate_amino_acids(&mut comp);
    }
    let mut food = Food {
        name,
        aliases,
        units,
        comp,
        gi,
        cap_pct,
        recipe: Vec::new(),
        swap: None,
        note: None,
        hidden: None,
        container: false,
    };
    // "note: a; b" keeps its semicolon: a piece that doesn't start a new
    // directive belongs to the one before.
    let mut last: Option<&mut Option<String>> = None;
    for p in parts.iter().skip(4) {
        for d in p.split(';').map(str::trim).filter(|d| !d.is_empty()) {
            if let Some(t) = d.strip_prefix("swap:") {
                food.swap = Some(t.trim().to_string());
                last = Some(&mut food.swap);
            } else if let Some(t) = d.strip_prefix("note:") {
                food.note = Some(t.trim().to_string());
                last = Some(&mut food.note);
            } else if let Some(t) = d.strip_prefix("hidden:") {
                food.hidden = Some(t.trim().to_string());
                last = Some(&mut food.hidden);
            } else if d == "container" {
                food.container = true;
                last = None;
            } else if let Some(Some(prev)) = last.as_deref_mut() {
                prev.push_str("; ");
                prev.push_str(d);
            } else {
                return Err(format!("line {n}: unknown note {d}"));
            }
        }
    }
    Ok((food, recipe_text))
}

/// Arginine and lysine, when a food doesn't give them, from its protein and
/// where that protein comes from. The shares of protein (arginine %,
/// lysine %) are typical of each source in USDA FoodData Central's amino
/// acid profiles: milk and cheese about 3.6/8.2, beef, pork and chicken
/// 6.3/8.5, fish 6.0/9.2, shrimp and crab 8.0/8.0, egg 6.5/7.3, almonds,
/// walnuts, cashews and other tree nuts 12.5/3.5, peanuts 12/3.6, tofu and
/// soybeans 7.3/6.2, wheat 4.3/2.4, beans, lentils and chickpeas 7.5/6.8,
/// cocoa 5.5/5.0. Other plant foods get a middling 6/4.5. A food made from
/// several sources gets their average, weighted by how much of each it has.
fn estimate_amino_acids(c: &mut Comp) {
    let protein = c.get(T::Protein);
    if protein <= 0.0 || c.get(T::Arginine) > 0.0 || c.get(T::Lysine) > 0.0 {
        return;
    }
    let level = |t: T| c.get(t).min(1.0);
    let sources: [(f64, f64, f64); 10] = [
        (level(T::Dairy), 3.6, 8.2),
        (level(T::Meat), 6.3, 8.5),
        (level(T::Fish), 6.0, 9.2),
        (level(T::Shellfish), 8.0, 8.0),
        (level(T::Egg), 6.5, 7.3),
        (level(T::Treenut), 12.5, 3.5),
        (level(T::Peanut), 12.0, 3.6),
        (level(T::Soy), 7.3, 6.2),
        ((c.get(T::Gluten) / 2000.0).min(1.0), 4.3, 2.4),
        (level(T::Cocoa), 5.5, 5.0),
    ];
    let mut w = 0.0;
    let (mut arg, mut lys) = (0.0, 0.0);
    for (k, a, l) in sources {
        if k > 0.05 {
            w += k;
            arg += k * a;
            lys += k * l;
        }
    }
    // Beans and lentils (their GOS gives them away), when nothing else does.
    if w == 0.0 && c.get(T::Gos) >= 0.2 {
        (w, arg, lys) = (1.0, 7.5, 6.8);
    }
    if w == 0.0 {
        (w, arg, lys) = (1.0, 6.0, 4.5);
    }
    // grams of protein × percent → mg.
    c.set(T::Arginine, protein * arg / w * 10.0);
    c.set(T::Lysine, protein * lys / w * 10.0);
}

impl Kb {
    pub fn parse(text: &str) -> Result<Kb, String> {
        let mut foods = Vec::new();
        let mut recipes: Vec<(usize, String, usize)> = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (food, recipe) = parse_line(line, i + 1)?;
            if let Some(r) = recipe {
                recipes.push((foods.len(), r, i + 1));
            }
            foods.push(food);
        }
        let mut kb = Kb { foods, index: HashMap::new() };
        kb.build_index()?;
        // Recipes: their parts by name, then their composition.
        for (idx, text, line) in &recipes {
            let mut parts = Vec::new();
            for part in text.split(',') {
                let part = part.trim();
                let (name, grams) = part.rsplit_once(' ').ok_or(format!("line {line}: recipe part {part}"))?;
                let g: f64 = grams.parse().map_err(|_| format!("line {line}: recipe part {part}"))?;
                let f = kb.lookup_exact(name).ok_or(format!("line {line}: no food called {name}"))?;
                parts.push((f, g));
            }
            kb.foods[*idx].recipe = parts;
        }
        let mut done = vec![false; kb.foods.len()];
        for (idx, _, _) in &recipes {
            kb.resolve(*idx, &mut done, 0)?;
        }
        Ok(kb)
    }

    fn resolve(&mut self, idx: usize, done: &mut Vec<bool>, depth: usize) -> Result<(), String> {
        if done[idx] || self.foods[idx].recipe.is_empty() {
            return Ok(());
        }
        if depth > 8 {
            return Err(format!("{}: recipes go round in a circle", self.foods[idx].name));
        }
        let parts = self.foods[idx].recipe.clone();
        for (p, _) in &parts {
            self.resolve(*p, done, depth + 1)?;
        }
        let total: f64 = parts.iter().map(|p| p.1).sum();
        let serving = self.foods[idx].serving_g();
        let k = serving / total;
        let mut comp = Comp::default();
        let mut carbs_gi = 0.0;
        let mut carbs = 0.0;
        for (p, g) in &parts {
            let f = &self.foods[*p];
            let c = f.comp_for(g * k);
            let cb = c.get(T::Carbs);
            if cb > 0.0 {
                carbs_gi += cb * f.gi_or_default();
                carbs += cb;
            }
            comp.add_scaled(&c, 1.0);
        }
        let f = &mut self.foods[idx];
        f.comp = comp;
        f.gi = if carbs > 0.0 { carbs_gi / carbs } else { 0.0 };
        done[idx] = true;
        Ok(())
    }

    fn build_index(&mut self) -> Result<(), String> {
        let mut index: HashMap<String, Vec<(Vec<String>, usize)>> = HashMap::new();
        let mut seen: HashMap<Vec<String>, usize> = HashMap::new();
        for (i, f) in self.foods.iter().enumerate() {
            for a in std::iter::once(&f.name).chain(f.aliases.iter()) {
                let w = words(a);
                if w.is_empty() {
                    continue;
                }
                if let Some(&other) = seen.get(&w) {
                    if other != i {
                        return Err(format!("\"{a}\" names both {} and {}", self.foods[other].name, f.name));
                    }
                    continue;
                }
                seen.insert(w.clone(), i);
                index.entry(w[0].clone()).or_default().push((w, i));
            }
        }
        for v in index.values_mut() {
            v.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        }
        self.index = index;
        Ok(())
    }

    /// The food called exactly this (by name or alias).
    pub fn lookup_exact(&self, name: &str) -> Option<usize> {
        let w = words(name);
        let first = w.first()?;
        self.index.get(first)?.iter().find(|(a, _)| *a == w).map(|(_, i)| *i)
    }

    /// The longest food name starting at word `i` of `toks` (separators
    /// end a name): (how many tokens, food).
    pub fn match_at(&self, toks: &[Tok], i: usize) -> Option<(usize, usize)> {
        let first = toks.get(i)?.word()?;
        let cands = self.index.get(first)?;
        'outer: for (alias, food) in cands {
            if i + alias.len() > toks.len() {
                continue;
            }
            for (k, w) in alias.iter().enumerate() {
                if toks[i + k].word() != Some(w.as_str()) {
                    continue 'outer;
                }
            }
            return Some((alias.len(), *food));
        }
        None
    }

    /// The longest food name anywhere in a phrase (for label ingredients):
    /// (food, how many words it covered).
    pub fn best_in(&self, phrase: &[Tok]) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize)> = None;
        for i in 0..phrase.len() {
            if let Some((len, f)) = self.match_at(phrase, i) {
                if best.is_none_or(|b| len > b.1) {
                    best = Some((f, len));
                }
            }
        }
        best
    }

    pub fn food(&self, i: usize) -> &Food {
        &self.foods[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knowledge_base_parses() {
        let kb = kb();
        assert!(kb.foods.len() > 300, "{} foods", kb.foods.len());
    }

    #[test]
    fn words_are_normalised() {
        assert_eq!(words("2 Slices of Whole-Wheat Toast"), vec!["2", "slice", "of", "whole", "wheat", "toast"]);
        assert_eq!(words("½ cup"), vec!["1/2", "cup"]);
        assert_eq!(words("100g rice"), vec!["100", "g", "rice"]);
        assert_eq!(words("tomatoes, cherries"), vec!["tomato", "cherry"]);
        assert_eq!(words("Frank's"), vec!["frank"]);
        assert_eq!(words("E621"), vec!["e621"]);
        assert_eq!(words("mac & cheese"), vec!["mac", "and", "cheese"]);
        assert_eq!(words("1.5 cups"), vec!["1.5", "cup"]);
        assert_eq!(words("toast x2"), vec!["toast", "x", "2"]);
    }

    #[test]
    fn separators() {
        let t = tokenize("eggs, toast; coffee + milk");
        assert_eq!(t.iter().filter(|t| **t == Tok::Sep).count(), 3);
    }

    #[test]
    fn longest_match_wins() {
        let kb = kb();
        let t = tokenize("whole wheat toast");
        let (len, f) = kb.match_at(&t, 0).unwrap();
        assert_eq!(len, 3);
        assert_eq!(kb.food(f).name, "whole wheat bread");
        let t = tokenize("gluten free bread");
        let (_, f) = kb.match_at(&t, 0).unwrap();
        assert_eq!(kb.food(f).name, "gluten free bread");
    }

    /// Dishes that were once aliases of a look-alike that lacked one of their allergens or diet triggers.
    #[test]
    fn look_alike_dishes_keep_their_own_triggers() {
        let kb = kb();
        let get = |name: &str, t: T| kb.food(kb.lookup_exact(name).unwrap_or_else(|| panic!("{name}"))).comp.get(t);
        for (dish, t) in [
            ("kung pao chicken", T::Peanut),
            ("carbonara", T::Egg),
            ("pecan pie", T::Treenut),
            ("philadelphia roll", T::Dairy),
            ("eggs royale", T::Fish),
            ("thousand island", T::Egg),
            ("gumbo", T::Gluten),
            ("sausage gravy", T::Dairy),
            ("mole sauce", T::Peanut),
            ("huevos con chorizo", T::Egg),
            ("carnitas taco", T::Meat),
        ] {
            assert!(get(dish, t) > 0.0, "{dish} should carry {t:?}");
        }
        for (dish, t) in [("chana masala", T::Meat), ("saag paneer", T::Meat), ("fudge", T::Gluten), ("pakora", T::Gluten), ("pad see ew", T::Peanut), ("arroz con leche", T::Egg)] {
            assert_eq!(get(dish, t), 0.0, "{dish} shouldn't carry {t:?}");
        }
        // Pork dishes aren't chicken tacos any more.
        for dish in ["carnitas", "al pastor", "birria"] {
            assert_ne!(kb.food(kb.lookup_exact(dish).unwrap()).name, "chicken taco", "{dish}");
        }
        // Mexican chorizo (fresh) and Spanish chorizo (dry-cured, fermented) are different foods.
        assert_eq!(kb.food(kb.lookup_exact("chorizo").unwrap()).name, "mexican chorizo");
        let per_g = |name: &str| get(name, T::Tyramine) / kb.food(kb.lookup_exact(name).unwrap()).serving_g();
        assert!(per_g("mexican chorizo") * 10.0 < per_g("spanish chorizo"));
    }

    #[test]
    fn recipes_are_resolved() {
        let kb = kb();
        let pho = kb.food(kb.lookup_exact("pho").unwrap());
        assert!(pho.comp.get(T::Glutamate) > 1000.0, "{}", pho.comp.get(T::Glutamate));
        assert!(pho.comp.get(T::Histamine) > 2.0);
        assert!(pho.gi > 40.0 && pho.gi < 70.0);
        let pizza = kb.food(kb.lookup_exact("pizza").unwrap());
        assert!(pizza.comp.get(T::Gluten) > 1000.0);
        assert!(pizza.comp.get(T::Dairy) > 0.5);
    }
}
