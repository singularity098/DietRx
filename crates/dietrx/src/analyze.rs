//! From what someone ate to a score per condition: the meal's words become
//! foods and amounts, the foods' triggers add up, and each condition's rules
//! (`conditions.rs`) turn the totals into points with reasons.

use std::collections::{BTreeSet, HashSet};

use crate::conditions::{self, Condition};
use crate::kb::{self, Kb, Tok};
use crate::model::*;
use crate::triggers::{self, Comp, N, T};

/// A food in a meal and how much of it.
#[derive(Debug, Clone)]
pub struct Item {
    /// None: the part of a label's nutrition panel no ingredient explains.
    pub food: Option<usize>,
    pub grams: f64,
    pub phrase: String,
    pub amount: String,
    /// On a label, inside a matched ingredient's brackets or in its
    /// "Contains:" line: it counts for presence, not amount.
    pub presence_only: bool,
}

// ------------------------------------------------------------------ meal text

fn number_word(w: &str) -> Option<f64> {
    Some(match w {
        "one" | "single" => 1.0,
        "two" | "couple" | "double" => 2.0,
        "three" | "triple" | "few" | "several" => 3.0,
        "four" => 4.0,
        "five" => 5.0,
        "six" => 6.0,
        "seven" => 7.0,
        "eight" => 8.0,
        "nine" => 9.0,
        "ten" => 10.0,
        "eleven" => 11.0,
        "twelve" | "dozen" => 12.0,
        "half" => 0.5,
        "quarter" => 0.25,
        "third" => 1.0 / 3.0,
        _ => return None,
    })
}

fn numeral(w: &str) -> Option<f64> {
    if let Some((a, b)) = w.split_once('/') {
        let a: f64 = a.parse().ok()?;
        let b: f64 = b.parse().ok()?;
        return (b > 0.0).then(|| a / b);
    }
    w.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0 && *v < 100_000.0)
}

fn size_word(w: &str) -> Option<f64> {
    Some(match w {
        "small" => 0.7,
        "little" => 0.4,
        "tiny" | "bit" => 0.3,
        "touch" => 0.2,
        "hint" | "smidge" | "smidgen" => 0.15,
        "mini" => 0.5,
        "medium" | "regular" | "normal" => 1.0,
        "large" | "big" => 1.4,
        "generous" | "extra" => 1.5,
        "heaping" | "heaped" => 1.3,
        "huge" | "jumbo" | "giant" | "lot" | "massive" => 2.0,
        _ => return None,
    })
}

/// Generic sizes, in grams; None for counted things (a slice, a piece),
/// which are a food's own serving unless the food says otherwise.
fn generic_unit(w: &str) -> Option<(&'static str, Option<f64>)> {
    Some(match w {
        "g" | "gram" | "gm" | "gr" | "grm" => ("g", Some(1.0)),
        "kg" | "kilo" | "kilogram" => ("kg", Some(1000.0)),
        "mg" | "milligram" => ("mg", Some(0.001)),
        "oz" | "ounce" => ("oz", Some(28.35)),
        "floz" => ("fl oz", Some(29.6)),
        "lb" | "pound" => ("lb", Some(453.6)),
        "ml" | "milliliter" | "millilitre" | "mls" => ("ml", Some(1.0)),
        "cl" => ("cl", Some(10.0)),
        "dl" => ("dl", Some(100.0)),
        "l" | "liter" | "litre" => ("litre", Some(1000.0)),
        "cup" => ("cup", Some(240.0)),
        "tbsp" | "tablespoon" | "tbs" | "tbl" | "tblsp" => ("tbsp", Some(15.0)),
        "tsp" | "teaspoon" => ("tsp", Some(5.0)),
        "spoon" | "spoonful" => ("spoonful", Some(15.0)),
        "glass" => ("glass", Some(250.0)),
        "mug" => ("mug", Some(350.0)),
        "can" | "tin" => ("can", Some(355.0)),
        "bottle" => ("bottle", Some(500.0)),
        "pint" => ("pint", Some(473.0)),
        "shot" => ("shot", Some(44.0)),
        "bowl" => ("bowl", Some(350.0)),
        "plate" | "plateful" => ("plate", Some(400.0)),
        "handful" => ("handful", Some(30.0)),
        "scoop" => ("scoop", Some(30.0)),
        "pinch" => ("pinch", Some(0.4)),
        "dash" => ("dash", Some(0.6)),
        "splash" => ("splash", Some(30.0)),
        "drizzle" => ("drizzle", Some(7.0)),
        "sprinkle" => ("sprinkle", Some(2.0)),
        "knob" => ("knob", Some(10.0)),
        "dollop" => ("dollop", Some(30.0)),
        "square" => ("square", Some(10.0)),
        "bite" => ("bite", Some(15.0)),
        "sip" => ("sip", Some(20.0)),
        "mouthful" => ("mouthful", Some(20.0)),
        "carton" => ("carton", Some(250.0)),
        "bag" => ("bag", Some(40.0)),
        "slice" => ("slice", None),
        "piece" | "pc" | "pcs" => ("piece", None),
        "serving" | "portion" | "helping" | "serve" => ("serving", None),
        "clove" => ("clove", None),
        "strip" | "rasher" => ("strip", None),
        "link" => ("link", None),
        "patty" => ("patty", None),
        "fillet" | "filet" => ("fillet", None),
        "stick" => ("stick", None),
        "bar" => ("bar", None),
        "sheet" => ("sheet", None),
        "wedge" => ("wedge", None),
        "spear" => ("spear", None),
        "stalk" => ("stalk", None),
        "ear" => ("ear", None),
        "head" => ("head", None),
        "packet" | "pack" | "sachet" => ("pack", None),
        "container" | "pot" | "tub" | "cupful" => ("container", None),
        _ => return None,
    })
}

const STOP: &[&str] = &[
    "a", "an", "the", "of", "some", "my", "i", "had", "ate", "have", "having", "eat", "eaten", "eating", "drank", "drink", "drinking",
    "for", "breakfast", "lunch", "dinner", "supper", "brunch", "snack", "about", "around", "approx", "approximately", "roughly",
    "just", "also", "on", "in", "at", "to", "top", "side", "today", "this", "morning", "tonight", "yesterday", "homemade", "from",
    "restaurant", "takeout", "takeaway", "am", "pm", "was", "were", "is", "are", "it", "that", "very", "really", "amount", "some",
    "few", "bunch", "lot", "lots", "like", "maybe", "probably", "with", "and", "plus", "then", "or", "w", "x", "each", "every",
    "plain", "fresh", "cooked", "raw", "hot", "cold", "warm", "iced", "grilled", "fried", "baked", "roasted", "steamed", "boiled",
    "organic", "bowlful", "cupful", "store", "bought", "went", "out", "got", "per", "we", "me", "us", "after", "before", "later",
    "quick", "late", "early", "night", "noon", "evening", "afternoon", "meal", "dish", "food", "piece", "thing", "stuff", "sliced",
    "chopped", "diced", "mixed", "topped", "covered", "dipped", "filled", "stuffed", "spread", "sauteed", "lightly", "heavily",
    "only", "both", "not", "no", "without", "less", "more", "added", "low", "fat", "free", "reduced", "light", "lite", "diet",
    // Joining words in Spanish, French, Italian and German dish names ("huevos con chorizo", "poulet et frites"): names that
    // need them ("pico de gallo", "tacos al pastor") are matched whole before these are skipped.
    "de", "del", "la", "el", "los", "las", "en", "al", "et", "und", "le", "les", "du", "des", "au", "aux", "di", "alla", "alle",
];

/// "with" in the languages dish names are often written in: "huevos con chorizo", "steak avec frites".
const WITH: &[&str] = &["with", "w", "con", "avec", "mit"];

fn is_stop(w: &str) -> bool {
    STOP.iter().any(|s| kb::singular(s) == w)
}

fn fmt_qty(q: f64) -> String {
    let whole = q.trunc();
    let frac = q - whole;
    let f = if (frac - 0.5).abs() < 0.02 {
        "½"
    } else if (frac - 0.25).abs() < 0.02 {
        "¼"
    } else if (frac - 0.75).abs() < 0.02 {
        "¾"
    } else if (frac - 1.0 / 3.0).abs() < 0.02 {
        "⅓"
    } else if (frac - 2.0 / 3.0).abs() < 0.02 {
        "⅔"
    } else if frac < 0.02 {
        ""
    } else {
        return format!("{:.1}", q).trim_end_matches(".0").to_string();
    };
    if whole == 0.0 && !f.is_empty() {
        f.to_string()
    } else {
        format!("{}{}", whole as i64, f)
    }
}

fn plural(unit: &str, q: f64) -> String {
    if q <= 1.0 + 1e-9 || ["g", "kg", "mg", "oz", "fl oz", "lb", "ml", "cl", "dl", "tbsp", "tsp"].contains(&unit) {
        return unit.to_string();
    }
    if unit.ends_with("ch") || unit.ends_with("sh") || unit.ends_with('s') || unit.ends_with('x') {
        format!("{unit}es")
    } else {
        format!("{unit}s")
    }
}

pub fn grams_text(g: f64) -> String {
    if g >= 1000.0 {
        format!("{:.1} kg", g / 1000.0).replace(".0 ", " ")
    } else if g >= 10.0 {
        format!("{:.0} g", g)
    } else if g >= 1.0 {
        format!("{:.1} g", g).replace(".0 ", " ")
    } else {
        format!("{:.2} g", g).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[derive(Default)]
struct Pending {
    qty: Option<f64>,
    last_was_number: bool,
    size: f64,
    unit: Option<(String, Option<f64>)>,
    words: Vec<String>,
}

impl Pending {
    fn new() -> Self {
        Pending { size: 1.0, ..Default::default() }
    }
    fn is_set(&self) -> bool {
        self.qty.is_some() || self.unit.is_some() || (self.size - 1.0).abs() > 1e-9
    }
}

/// A meal as typed: the foods found, in order, and the words that weren't.
pub fn parse_meal(text: &str) -> (Vec<Item>, Vec<String>, bool) {
    let kb = kb::kb();
    let toks = kb::tokenize(text);
    let mut items: Vec<Item> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    let mut unknown_run: Vec<String> = Vec::new();
    let mut p = Pending::new();
    let mut after_with = false;
    // The last item in this part of the text that was given no amount of its own.
    let mut bare_item: Option<usize> = None;
    let mut leftovers = false;
    let all_units: HashSet<&str> = kb.foods.iter().flat_map(|f| f.units.iter().map(|u| u.0.as_str())).collect();

    let flush_unknown = |run: &mut Vec<String>, unknown: &mut Vec<String>| {
        if !run.is_empty() {
            unknown.push(run.join(" "));
            run.clear();
        }
    };

    let mut i = 0;
    while i < toks.len() {
        let w = match &toks[i] {
            Tok::Sep => {
                // An amount with no food after it is the last food's ("coffee, 2 cups").
                if p.is_set() {
                    if let Some(b) = bare_item.take() {
                        apply_late(kb, &mut items[b], &p);
                    }
                }
                p = Pending::new();
                after_with = false;
                flush_unknown(&mut unknown_run, &mut unknown);
                i += 1;
                continue;
            }
            Tok::Word(w, _) => w.clone(),
        };
        if let Some((len, f)) = kb.match_at(&toks, i) {
            flush_unknown(&mut unknown_run, &mut unknown);
            let phrase: Vec<String> = toks[i..i + len].iter().filter_map(|t| t.raw().map(str::to_string)).collect();
            let mut item = make_item(kb, f, &p, after_with, phrase.join(" "));
            // "toast x2"
            if toks.get(i + len).and_then(|t| t.word()) == Some("x") {
                if let Some(n) = toks.get(i + len + 1).and_then(|t| t.word()).and_then(numeral) {
                    item.grams *= n;
                    item.amount = format!("{} × {}", fmt_qty(n), item.amount);
                    i += 2;
                }
            }
            bare_item = if p.is_set() { None } else { Some(items.len()) };
            items.push(item);
            p = Pending::new();
            i += len;
            continue;
        }
        if WITH.contains(&w.as_str()) {
            after_with = true;
            flush_unknown(&mut unknown_run, &mut unknown);
            p = Pending::new();
            i += 1;
            continue;
        }
        if w == "leftover" {
            leftovers = true;
            i += 1;
            continue;
        }
        if w == "fl" && toks.get(i + 1).and_then(|t| t.word()) == Some("oz") {
            p.unit = Some(("fl oz".into(), Some(29.6)));
            p.words.push("fl oz".into());
            i += 2;
            continue;
        }
        if let Some(n) = numeral(&w) {
            flush_unknown(&mut unknown_run, &mut unknown);
            p.qty = Some(match (p.qty, p.last_was_number) {
                (Some(q), true) if w.contains('/') => q + n,     // "1 1/2"
                (Some(q), true) => (q + n) / 2.0,                // "2-3"
                (Some(q), false) => q * n,
                (None, _) => n,
            });
            p.last_was_number = true;
            p.words.push(w);
            i += 1;
            continue;
        }
        p.last_was_number = false;
        if (w == "a" || w == "an") && p.qty.is_none() {
            // "a coffee" is an amount: a whole one, not a side.
            p.qty = Some(1.0);
            p.words.push(w);
            i += 1;
            continue;
        }
        if let Some(n) = number_word(&w) {
            p.qty = Some(p.qty.map_or(n, |q| q * n));
            p.words.push(w);
            i += 1;
            continue;
        }
        if let Some(s) = size_word(&w) {
            p.size *= s;
            p.words.push(w);
            i += 1;
            continue;
        }
        if let Some((name, g)) = generic_unit(&w) {
            p.unit = Some((name.to_string(), g));
            p.words.push(w);
            i += 1;
            continue;
        }
        if all_units.contains(w.as_str()) && w.len() > 2 {
            p.unit = Some((w.clone(), None));
            p.words.push(w);
            i += 1;
            continue;
        }
        if is_stop(&w) || w.len() <= 1 {
            i += 1;
            continue;
        }
        unknown_run.push(toks[i].raw().unwrap_or(&w).to_string());
        i += 1;
    }
    if p.is_set() {
        if let Some(b) = bare_item {
            apply_late(kb, &mut items[b], &p);
        }
    }
    flush_unknown(&mut unknown_run, &mut unknown);
    (items, unknown, leftovers)
}

fn amount_grams(kb: &Kb, f: usize, p: &Pending, after_with: bool) -> (f64, String) {
    let food = kb.food(f);
    let q = p.qty.unwrap_or(1.0);
    let (unit_g, unit_name) = match &p.unit {
        Some((u, g)) => match food.unit_g(u) {
            Some(fg) => (fg, u.clone()),
            None => match g {
                Some(g) => (*g, u.clone()),
                None => (food.serving_g(), u.clone()),
            },
        },
        None => {
            if after_with && p.qty.is_none() {
                if let Some(side) = food.unit_g("side") {
                    return (side * p.size, "a little".into());
                }
            }
            // "6 crackers", "4 prunes": a count of the food's own unit, when it has one.
            let own = p.qty.and_then(|_| {
                food.units.iter().skip(1).find(|(u, _)| {
                    std::iter::once(&food.name).chain(food.aliases.iter()).any(|n| {
                        let w = n.to_lowercase();
                        w == *u || w == format!("{u}s") || w == format!("{u}es")
                    })
                })
            });
            match own {
                Some((u, g)) => (*g, u.clone()),
                None => (food.serving_g(), food.serving_unit().to_string()),
            }
        }
    };
    let grams = q * unit_g * p.size;
    let size = if (p.size - 1.0).abs() > 1e-9 {
        if p.size < 0.5 {
            "a little ".to_string()
        } else if p.size < 1.0 {
            "small ".to_string()
        } else {
            "large ".to_string()
        }
    } else {
        String::new()
    };
    let text = match unit_name.as_str() {
        "g" | "kg" | "mg" | "ml" | "cl" | "dl" | "oz" | "fl oz" | "lb" | "litre" => format!("{} {}", fmt_qty(q), unit_name),
        _ => format!("{} {}{}", fmt_qty(q), size, plural(&unit_name, q)),
    };
    (grams, text)
}

fn make_item(kb: &Kb, f: usize, p: &Pending, after_with: bool, phrase: String) -> Item {
    let (grams, amount) = amount_grams(kb, f, p, after_with);
    Item { food: Some(f), grams, phrase, amount, presence_only: false }
}

/// An amount given after the food ("coffee, 2 cups").
fn apply_late(kb: &Kb, item: &mut Item, p: &Pending) {
    if let Some(f) = item.food {
        let (g, a) = amount_grams(kb, f, p, false);
        item.grams = g;
        item.amount = a;
    }
}

// ------------------------------------------------------------------ scoring

struct Scored {
    comps: Vec<Comp>,
    total: Comp,
}

/// The items' triggers, the meal-level ones worked out, and the nutrition
/// panel (when there is one) taking over from the estimates.
fn add_up(kb: &Kb, items: &mut Vec<Item>, panel: Option<&NutritionFacts>, leftovers: bool) -> Scored {
    let mut comps: Vec<Comp> = items
        .iter()
        .map(|it| match (it.food, it.presence_only) {
            (Some(f), false) => kb.food(f).comp_for(it.grams),
            _ => Comp::default(),
        })
        .collect();

    if let Some(panel) = panel {
        let pairs = [
            (T::Kcal, panel.kcal),
            (T::Carbs, panel.carbs_g),
            (T::Sugar, panel.sugar_g),
            (T::Added, panel.added_sugar_g),
            (T::Fiber, panel.fiber_g),
            (T::Fat, panel.fat_g),
            (T::Protein, panel.protein_g),
            (T::Sodium, panel.sodium_mg),
            (T::Potassium, panel.potassium_mg),
            (T::Caffeine, panel.caffeine_mg),
        ];
        let est_sugar: f64 = comps.iter().map(|c| c.get(T::Sugar)).sum();
        let mut rest = Comp::default();
        for (t, v) in pairs {
            let Some(v) = v else { continue };
            let est: f64 = comps.iter().map(|c| c.get(t)).sum();
            if est > 1e-6 {
                for c in comps.iter_mut() {
                    let x = c.get(t) * v / est;
                    c.set(t, x);
                }
            } else if v > 0.0 {
                rest.set(t, v);
            }
        }
        // Sucrose follows the panel's sugar.
        if let Some(s) = panel.sugar_g {
            if est_sugar > 1e-6 {
                for c in comps.iter_mut() {
                    let x = c.get(T::Sucrose) * s / est_sugar;
                    c.set(T::Sucrose, x);
                }
            }
        }
        if rest.0.iter().any(|v| *v > 0.0) {
            items.push(Item { food: None, grams: 0.0, phrase: String::new(), amount: String::new(), presence_only: false });
            comps.push(rest);
        }
    }

    if leftovers {
        let mut c = Comp::default();
        c.set(T::Histamine, 0.8);
        items.push(Item { food: None, grams: 0.0, phrase: "leftover".into(), amount: String::new(), presence_only: false });
        comps.push(c);
    }

    // Per item: net carbs, starch and glycemic load.
    for (it, c) in items.iter().zip(comps.iter_mut()) {
        let carbs = c.get(T::Carbs);
        let fiber = c.get(T::Fiber);
        let sugar = c.get(T::Sugar);
        c.set(T::NetCarbs, (carbs - fiber).max(0.0));
        c.set(T::Starch, (carbs - sugar - fiber).max(0.0));
        let gi = it.food.map(|f| kb.food(f).gi_or_default()).unwrap_or(55.0);
        c.set(T::Gl, (carbs - fiber).max(0.0) * gi / 100.0);
        c.set(T::ArgExcess, (c.get(T::Arginine) - c.get(T::Lysine)).max(0.0));
    }
    let mut total = Comp::default();
    for c in &comps {
        total.add_scaled(c, 1.0);
    }
    // Lysine anywhere in the meal offsets arginine anywhere in it (cheese
    // with the nuts), so the meal's excess is worked out from its totals.
    total.set(T::ArgExcess, (total.get(T::Arginine) - total.get(T::Lysine)).max(0.0));
    // Protein, fat and fibre slow the sugar down: up to 40% less.
    let slow = (1.0 - 0.006 * (total.get(T::Protein) + total.get(T::Fat)) - 0.015 * total.get(T::Fiber)).clamp(0.6, 1.0);
    for c in comps.iter_mut() {
        let g = c.get(T::Gl) * slow;
        c.set(T::Gl, g);
    }
    total.set(T::Gl, total.get(T::Gl) * slow);
    Scored { comps, total }
}

fn item_label(kb: &Kb, it: &Item) -> String {
    match it.food {
        Some(f) => {
            let name = &kb.food(f).name;
            if it.phrase.is_empty() || kb::words(name) == kb::words(&it.phrase) {
                name.clone()
            } else {
                it.phrase.clone()
            }
        }
        None if it.phrase == "leftover" => "leftovers".into(),
        None => "the nutrition label".into(),
    }
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Scores items for the chosen conditions.
pub fn score(items: Vec<Item>, unrecognized: Vec<String>, chosen: &[ChosenCondition], panel: Option<&NutritionFacts>, leftovers: bool) -> MealAnalysis {
    score_with(items, unrecognized, chosen, panel, leftovers, &[])
}

/// A medication being taken, by name, and what's known about it.
pub type TakenMed<'a> = (&'a str, &'static crate::meds::Class);

/// Scores items, and checks them against the medications being taken.
pub fn score_with(
    mut items: Vec<Item>,
    unrecognized: Vec<String>,
    chosen: &[ChosenCondition],
    panel: Option<&NutritionFacts>,
    leftovers: bool,
    meds: &[TakenMed],
) -> MealAnalysis {
    let kb = kb::kb();
    let coverage = if !items.iter().any(|i| i.food.is_some()) {
        Coverage::None
    } else if unrecognized.is_empty() {
        Coverage::Full
    } else {
        Coverage::Partial
    };
    let s = add_up(kb, &mut items, panel, leftovers);
    let total = &s.total;

    let conds: Vec<(&Condition, Strictness)> =
        chosen.iter().filter_map(|c| conditions::by_id(&c.id).map(|cond| (cond, c.strictness))).collect();

    // item index → (condition index → net points), for trade-offs and swaps.
    let mut per_item: Vec<Vec<f64>> = vec![vec![0.0; conds.len()]; items.len()];
    let mut scores = Vec::new();
    let mut used_hidden: BTreeSet<usize> = BTreeSet::new();
    let mut food_notes: Vec<String> = Vec::new();

    for (ci, (cond, strict)) in conds.iter().enumerate() {
        let (half_k, floor_d) = match strict {
            Strictness::Relaxed => (2.0, -2.0),
            Strictness::Standard => (1.0, 0.0),
            Strictness::Strict => (0.5, 1.0),
        };
        let mut harm_keep = 1.0;
        let mut benefit = 0.0;
        let mut floor: f64 = 1.0;
        let mut reasons = Vec::new();
        let mut swaps: Vec<String> = Vec::new();
        for rule in &cond.rules {
            let load = total.get(rule.t);
            let x = (load - rule.above).max(0.0) / (rule.half * half_k);
            let pts = rule.max.abs() * (1.0 - 0.5f64.powf(x));
            // Present at all? (a food with a real serving's worth of it, however little was eaten)
            let present: Vec<usize> = if rule.floor > 0.0 {
                items
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| it.food.is_some_and(|f| kb.food(f).comp.get(rule.t) >= rule.floor_at))
                    .map(|(i, _)| i)
                    .collect()
            } else {
                Vec::new()
            };
            let floored = !present.is_empty();
            if floored {
                floor = floor.max((rule.floor + floor_d).clamp(1.0, 10.0));
            }
            if pts < 0.25 && !floored {
                continue;
            }
            // Where it comes from, biggest first.
            let mut from: Vec<(usize, f64)> = s
                .comps
                .iter()
                .enumerate()
                .map(|(i, c)| (i, c.get(rule.t)))
                .filter(|(_, v)| *v > load * 0.04 && *v > 1e-9)
                .collect();
            from.sort_by(|a, b| b.1.total_cmp(&a.1));
            for &i in &present {
                if !from.iter().any(|f| f.0 == i) {
                    from.push((i, 0.0));
                }
            }
            for &(i, v) in &from {
                let share = if load > 1e-9 { v / load } else { 1.0 / from.len() as f64 };
                per_item[i][ci] += if rule.max > 0.0 { share * pts.max(if floored { 1.0 } else { 0.0 }) } else { -share * pts };
            }
            let hidden = from.iter().any(|(i, _)| items[*i].food.is_some_and(|f| kb.food(f).hidden.is_some()));
            if hidden || rule.max > 0.0 {
                for (i, _) in &from {
                    if let Some(f) = items[*i].food {
                        if kb.food(f).hidden.is_some() || !kb.food(f).recipe.is_empty() {
                            used_hidden.insert(*i);
                        }
                    }
                }
            }
            let detail = from
                .iter()
                .take(4)
                .map(|(i, v)| {
                    let it = &items[*i];
                    let amt = triggers::amount_text(rule.t, *v);
                    if amt.is_empty() || *v <= 0.0 {
                        item_label(kb, it)
                    } else {
                        format!("{} ({amt})", item_label(kb, it))
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            if rule.max > 0.0 {
                harm_keep *= 1.0 - (pts / 9.0).min(1.0);
                // Swaps for the foods doing the damage.
                if pts >= 1.5 || floored {
                    for (i, v) in &from {
                        if let Some(f) = items[*i].food {
                            let food = kb.food(f);
                            if let Some(sw) = &food.swap {
                                if (load <= 0.0 || *v >= load * 0.3) && !swaps.iter().any(|s| s.contains(sw.as_str())) {
                                    swaps.push(format!("{}: {}", cap_first(&food.name), sw));
                                }
                            }
                            if let Some(n) = &food.note {
                                if !food_notes.contains(n) {
                                    food_notes.push(n.clone());
                                }
                            }
                        }
                    }
                }
                reasons.push(Reason {
                    text: rule.why.to_string(),
                    detail,
                    points: if floored { pts.max(rule.floor + floor_d - 1.0).min(9.0) } else { pts },
                    benefit: false,
                    hidden,
                });
            } else {
                benefit += pts;
                reasons.push(Reason { text: rule.why.to_string(), detail, points: pts, benefit: true, hidden: false });
            }
        }
        let harm = 9.0 * (1.0 - harm_keep);
        let exact = (1.0 + harm - benefit.min(3.0)).clamp(1.0, 10.0).max(floor);
        let score = (exact.round() as u8).clamp(1, 10);
        reasons.sort_by(|a, b| (b.benefit as u8).cmp(&(a.benefit as u8)).reverse().then(b.points.total_cmp(&a.points)));
        let notes: Vec<String> = cond
            .notes
            .iter()
            .filter(|(t, _)| total.get(*t) > 1e-6 || items.iter().any(|it| it.presence_only && it.food.is_some_and(|f| kb.food(f).comp.get(*t) > 0.0)))
            .map(|(_, n)| n.to_string())
            .fold(Vec::new(), |mut v, n| {
                if !v.contains(&n) {
                    v.push(n);
                }
                v
            });
        scores.push(ConditionScore {
            id: cond.id.to_string(),
            name: cond.name.to_string(),
            score,
            exact,
            level: level_of(score),
            reasons,
            notes,
            swaps,
        });
    }
    scores.sort_by(|a, b| b.exact.total_cmp(&a.exact));
    let overall = scores.iter().map(|s| s.score).max().unwrap_or(1);

    // A food that helps one health condition and harms another (diets and
    // allergies are yes-or-no matters, not trade-offs).
    let health = |c: usize| !matches!(conds[c].0.group, "Diets" | "Allergies & intolerances");
    let mut tradeoffs = Vec::new();
    for (i, row) in per_item.iter().enumerate() {
        if items[i].food.is_none() {
            continue;
        }
        let helps: Vec<&str> = row.iter().enumerate().filter(|(c, v)| health(*c) && **v <= -0.4).map(|(c, _)| conds[c].0.name).collect();
        let mut hurts: Vec<(usize, f64)> = row.iter().enumerate().filter(|(c, v)| health(*c) && **v >= 1.0).map(|(c, v)| (c, *v)).collect();
        hurts.sort_by(|a, b| b.1.total_cmp(&a.1));
        if !helps.is_empty() && !hurts.is_empty() {
            let names: Vec<&str> = hurts.iter().take(3).map(|(c, _)| conds[*c].0.name).collect();
            let more = if hurts.len() > 3 { format!(" (and {} more)", hurts.len() - 3) } else { String::new() };
            tradeoffs.push(format!(
                "{} helps with {}, but counts against {}{}.",
                cap_first(&item_label(kb, &items[i])),
                helps.join(" and "),
                names.join(" and "),
                more
            ));
        }
    }

    // Hidden triggers: label names that hide something that matters here
    // (or anything hidden, with no conditions chosen), and the hidden parts of dishes.
    let mut hidden: Vec<HiddenFinding> = Vec::new();
    let mut seen = HashSet::new();
    for (i, it) in items.iter().enumerate() {
        let Some(f) = it.food else { continue };
        let food = kb.food(f);
        let matters = conds.is_empty() || used_hidden.contains(&i) || per_item[i].iter().any(|v| *v >= 0.5);
        if !matters {
            continue;
        }
        if let Some(h) = &food.hidden {
            if seen.insert(food.name.clone()) {
                hidden.push(HiddenFinding { ingredient: if it.phrase.is_empty() { food.name.clone() } else { it.phrase.clone() }, explanation: h.clone() });
            }
        }
        for (p, _) in &food.recipe {
            let part = kb.food(*p);
            if let Some(h) = &part.hidden {
                // Only when the part carries something a chosen condition scores.
                let relevant = conds.is_empty()
                    || conds.iter().any(|(c, _)| c.rules.iter().any(|r| r.max > 0.0 && part.comp.get(r.t) > 0.0));
                if relevant && seen.insert(part.name.clone()) {
                    hidden.push(HiddenFinding {
                        ingredient: format!("{} (in {})", part.name, item_label(kb, it)),
                        explanation: h.clone(),
                    });
                }
            }
        }
    }

    let t = total;
    let totals = Totals {
        kcal: t.get(T::Kcal),
        carbs_g: t.get(T::Carbs),
        sugar_g: t.get(T::Sugar),
        added_sugar_g: t.get(T::Added),
        sucrose_g: t.get(T::Sucrose),
        fiber_g: t.get(T::Fiber),
        fat_g: t.get(T::Fat),
        protein_g: t.get(T::Protein),
        sodium_mg: t.get(T::Sodium),
        potassium_mg: t.get(T::Potassium),
        caffeine_mg: t.get(T::Caffeine),
        alcohol_g: t.get(T::Alcohol),
        glycemic_load: t.get(T::Gl),
        net_carbs_g: t.get(T::NetCarbs),
    };
    let dose_notes = dose_notes(&totals);

    let shown: Vec<&Item> = items.iter().filter(|it| it.food.is_some() && !it.presence_only).collect();
    let mut names: Vec<String> = Vec::new();
    for it in &shown {
        let n = cap_first(&kb.food(it.food.unwrap()).name);
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let title = if names.len() > 3 { format!("{}, …", names[..3].join(", ")) } else { names.join(", ") };
    let analyzed = shown
        .iter()
        .map(|it| {
            let food = kb.food(it.food.unwrap());
            AnalyzedItem {
                phrase: it.phrase.clone(),
                food: food.name.clone(),
                grams: it.grams,
                amount: if it.amount.is_empty() { grams_text(it.grams) } else { format!("{} · {}", it.amount, grams_text(it.grams)) },
                parts: food.recipe.iter().map(|(p, _)| kb.food(*p).name.clone()).collect(),
            }
        })
        .collect();

    food_notes.truncate(4);
    let parts: Vec<(String, Comp)> =
        items.iter().zip(&s.comps).filter(|(it, _)| it.food.is_some()).map(|(it, c)| (item_label(kb, it), *c)).collect();
    let motility = crate::motility::meal_notes(total, &parts);
    let med_notes = med_notes(total, meds);
    MealAnalysis { title, items: analyzed, unrecognized, coverage, scores, overall, totals, dose_notes, tradeoffs, hidden, notes: food_notes, motility, med_notes }
}

/// What the medications being taken have to do with a meal's triggers.
pub fn med_notes(total: &Comp, meds: &[TakenMed]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (name, class) in meds {
        for (t, amount, note) in class.foods {
            let v = total.get(*t);
            if v > 1e-6 && v >= *amount {
                let line = format!("{name}: {note}");
                if !out.contains(&line) {
                    out.push(line);
                }
            }
        }
    }
    out
}

/// What stands out in the amounts, whatever the conditions.
pub fn dose_notes(t: &Totals) -> Vec<String> {
    let mut v = Vec::new();
    let sugar = t.added_sugar_g.max(t.sugar_g * 0.0);
    if t.added_sugar_g >= 25.0 {
        v.push(format!(
            "Very high in added sugar: {:.0} g (about {:.0} teaspoons). The WHO suggests keeping added sugar under 25 g a day.",
            t.added_sugar_g,
            t.added_sugar_g / 4.0
        ));
    } else if t.sugar_g >= 30.0 {
        v.push(format!("High in sugar: {:.0} g (about {:.0} teaspoons), mostly natural.", t.sugar_g, t.sugar_g / 4.0));
    } else if sugar >= 12.0 {
        v.push(format!("Moderate added sugar: {:.0} g (about {:.0} teaspoons).", t.added_sugar_g, t.added_sugar_g / 4.0));
    }
    if t.sodium_mg >= 1150.0 {
        v.push(format!(
            "Very high in sodium: {:.0} mg — {:.0}% of the 2,300 mg daily limit in one go.",
            t.sodium_mg,
            t.sodium_mg / 23.0
        ));
    } else if t.sodium_mg >= 700.0 {
        v.push(format!("High in sodium: {:.0} mg ({:.0}% of a day's limit).", t.sodium_mg, t.sodium_mg / 23.0));
    }
    if t.caffeine_mg >= 200.0 {
        v.push(format!("{:.0} mg of caffeine: half or more of the 400 mg/day most adults can safely have.", t.caffeine_mg));
    } else if t.caffeine_mg >= 60.0 {
        v.push(format!("{:.0} mg of caffeine (a cup of coffee is about 95 mg).", t.caffeine_mg));
    }
    if t.alcohol_g >= 7.0 {
        v.push(format!("{:.1} standard drinks of alcohol ({:.0} g).", t.alcohol_g / 14.0, t.alcohol_g).replace(".0 standard", " standard"));
    }
    if t.glycemic_load >= 30.0 {
        v.push(format!("A very high glycemic load ({:.0}): expect a big rise in blood sugar.", t.glycemic_load));
    } else if t.glycemic_load >= 20.0 {
        v.push(format!("A high glycemic load ({:.0}).", t.glycemic_load));
    }
    if t.kcal >= 1000.0 {
        v.push(format!("A large meal: about {:.0} kcal.", t.kcal));
    }
    if t.fat_g >= 35.0 {
        v.push(format!("High in fat: {:.0} g.", t.fat_g));
    }
    if t.fiber_g >= 8.0 {
        v.push(format!("A good amount of fibre: {:.0} g.", t.fiber_g));
    }
    v
}

/// The whole of it, from text.
pub fn analyze_text(text: &str, chosen: &[ChosenCondition]) -> MealAnalysis {
    analyze_text_with(text, chosen, &[])
}

pub fn analyze_text_with(text: &str, chosen: &[ChosenCondition], meds: &[TakenMed]) -> MealAnalysis {
    let (items, unknown, leftovers) = parse_meal(text);
    score_with(items, unknown, chosen, None, leftovers, meds)
}

/// Every trigger amount of a meal (for insights).
pub fn meal_comp(items: &mut Vec<Item>, panel: Option<&NutritionFacts>, leftovers: bool) -> (Comp, Vec<Comp>) {
    let s = add_up(kb::kb(), items, panel, leftovers);
    (s.total, s.comps)
}

pub fn n_triggers() -> usize {
    N
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cond(ids: &[&str]) -> Vec<ChosenCondition> {
        ids.iter().map(|id| ChosenCondition { id: id.to_string(), strictness: Strictness::Standard }).collect()
    }

    fn score_of(a: &MealAnalysis, id: &str) -> u8 {
        a.scores.iter().find(|s| s.id == id).unwrap().score
    }

    #[test]
    fn parses_amounts() {
        let (items, unknown, _) = parse_meal("2 slices whole wheat toast with butter, a large coffee");
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].grams, 64.0);
        assert_eq!(items[1].grams, 7.0); // a pat of butter "with"
        assert!((items[2].grams - 240.0 * 1.4).abs() < 1e-6);
    }

    #[test]
    fn units_and_late_amounts() {
        let (items, _, _) = parse_meal("100g rice; coffee, 2 cups; half a bagel");
        assert_eq!(items[0].grams, 100.0);
        assert_eq!(items[1].grams, 480.0);
        assert_eq!(items[2].grams, 52.5);
    }

    #[test]
    fn whole_wheat_toast_is_near_ten_for_gluten() {
        let a = analyze_text("whole wheat toast", &cond(&["gluten_free"]));
        assert!(score_of(&a, "gluten_free") >= 9, "{:?}", a.scores);
    }

    #[test]
    fn a_little_garlic_is_middling_for_low_fodmap() {
        let a = analyze_text("a small amount of garlic", &cond(&["low_fodmap"]));
        let s = score_of(&a, "low_fodmap");
        assert!((4..=6).contains(&s), "{s}");
        let a = analyze_text("3 cloves of garlic", &cond(&["low_fodmap"]));
        assert!(score_of(&a, "low_fodmap") >= 8);
    }

    #[test]
    fn pho_is_a_headache_trigger() {
        let a = analyze_text("a bowl of pho", &cond(&["headache"]));
        assert!(score_of(&a, "headache") >= 8, "{:?}", a.scores);
        assert!(!a.hidden.is_empty());
    }

    #[test]
    fn coffee_helps_sibo_and_is_mixed_for_the_heart() {
        let a = analyze_text("a cup of coffee", &cond(&["sibo", "arrhythmia", "dysautonomia"]));
        assert_eq!(score_of(&a, "sibo"), 1);
        assert!(score_of(&a, "arrhythmia") <= 2);
        let sibo = a.scores.iter().find(|s| s.id == "sibo").unwrap();
        assert!(sibo.reasons.iter().any(|r| r.benefit));
        assert!(a.scores.iter().find(|s| s.id == "arrhythmia").unwrap().notes.iter().any(|n| n.contains("Taper")));
        let a = analyze_text("3 energy drinks", &cond(&["arrhythmia"]));
        assert!(score_of(&a, "arrhythmia") >= 9);
    }

    #[test]
    fn vegan_and_vegetarian() {
        let c = cond(&["vegan", "vegetarian"]);
        let a = analyze_text("cheese pizza", &c);
        assert_eq!(score_of(&a, "vegan"), 10);
        assert_eq!(score_of(&a, "vegetarian"), 1);
        let a = analyze_text("caesar salad", &c);
        assert!(score_of(&a, "vegetarian") >= 9, "anchovies");
        let a = analyze_text("rice and black beans with salsa", &c);
        assert_eq!(score_of(&a, "vegan"), 1);
    }

    #[test]
    fn dose_matters_for_sugar() {
        let c = cond(&["blood_sugar"]);
        let soda = analyze_text("a can of coke", &c);
        let eggs = analyze_text("2 eggs", &c);
        assert!(score_of(&soda, "blood_sugar") >= 6);
        assert_eq!(score_of(&eggs, "blood_sugar"), 1);
        let big = analyze_text("3 cans of coke", &c);
        assert!(score_of(&big, "blood_sugar") > score_of(&soda, "blood_sugar"));
        assert!(!big.dose_notes.is_empty());
    }

    #[test]
    fn salt_is_a_tradeoff() {
        let a = analyze_text("electrolyte drink, salted pretzels", &cond(&["dysautonomia", "hypertension"]));
        assert!(!a.tradeoffs.is_empty(), "{:?}", a);
    }

    #[test]
    fn unknown_words_are_reported() {
        let a = analyze_text("zorblax with rice", &cond(&["sibo"]));
        assert_eq!(a.unrecognized, vec!["zorblax"]);
    }

    #[test]
    fn coverage_says_how_much_was_recognised() {
        let c = cond(&["sibo"]);
        assert_eq!(analyze_text("rice", &c).coverage, Coverage::Full);
        assert_eq!(analyze_text("zorblax with rice", &c).coverage, Coverage::Partial);
        assert_eq!(analyze_text("zorblax", &c).coverage, Coverage::None);
    }

    #[test]
    fn spanish_joining_words() {
        let (items, unknown, _) = parse_meal("pollo con arroz y frijoles");
        assert!(unknown.is_empty(), "{unknown:?}");
        let names: Vec<&str> = items.iter().map(|i| kb::kb().food(i.food.unwrap()).name.as_str()).collect();
        assert_eq!(names, vec!["chicken", "white rice", "black beans"]);
        // "con" works like "with": a side's worth of salsa.
        let (items, unknown, _) = parse_meal("huevos con salsa");
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(kb::kb().food(items[0].food.unwrap()).name, "egg");
        assert_eq!(items[1].grams, 32.0);
        // Names with joining words in them still match whole.
        let (items, _, _) = parse_meal("cafe con leche, arroz con pollo, pico de gallo");
        let names: Vec<&str> = items.iter().map(|i| kb::kb().food(i.food.unwrap()).name.as_str()).collect();
        assert_eq!(names, vec!["latte", "arroz con pollo", "salsa"]);
    }

    #[test]
    fn huevos_con_chorizo_is_eggs_and_fresh_chorizo() {
        let c = cond(&["egg_free", "histamine", "headache"]);
        let a = analyze_text("huevos con chorizo", &c);
        assert!(a.unrecognized.is_empty(), "{:?}", a.unrecognized);
        assert!(score_of(&a, "egg_free") >= 9);
        // Fresh Mexican chorizo isn't fermented: far less tyramine than the dry-cured Spanish kind.
        let spanish = analyze_text("60 g spanish chorizo", &c);
        assert!(score_of(&a, "headache") < score_of(&spanish, "headache"));
        assert!(score_of(&a, "histamine") < score_of(&spanish, "histamine"));
    }

    #[test]
    fn sucrose_and_honey() {
        let c = cond(&["sucrose"]);
        assert!(score_of(&analyze_text("a tablespoon of sugar", &c), "sucrose") >= 7);
        assert!(score_of(&analyze_text("a teaspoon of honey", &c), "sucrose") <= 2);
    }
}
